//! Le budget de calcul de la plateforme, mesuré sur le module compilé.
//!
//! La plateforme arrête un appel à un milliard d'instructions Wasm et à 200 appels à l'hôte. Un
//! test natif ne voit ni l'un ni l'autre : [`Module::call`] joue l'opération sur le binaire
//! `--release`, dans le moteur de la plateforme (Extism), le mock du SDK derrière la passerelle.
//! Cet Extism est plus récent que celui de la plateforme, et compte 2 à 10 % de plus.
//!
//! Inclus par `#[path]` depuis `modules/*/tests/budget.rs`, comme `support/scenarios.rs`.

use std::path::Path;
use std::process::Command;
use std::sync::Arc;

use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use extism::{CompiledPlugin, Manifest, Plugin, PluginBuilder, UserData, Wasm, PTR};
use portaki_sdk::host::runtime::HostBackend;
use portaki_test_utils::{MockContextBuilder, MockHostFunctions};
use serde_json::{json, Value};

/// `WASM_FUEL` de la plateforme.
pub const FUEL: u64 = 1_000_000_000;
/// `MAX_HOST_CALLS` de la plateforme.
pub const HOST_CALLS: usize = 200;

/// Ce qu'un appel a coûté, et ce qu'il a rendu.
#[derive(Debug)]
pub struct Call {
    pub fuel: u64,
    pub host_calls: usize,
    /// La réponse du module, ou l'erreur du moteur (`plugin ran out of fuel`).
    pub output: Result<Value, String>,
}

struct Gateway {
    host: Arc<MockHostFunctions>,
    file: Vec<u8>,
    calls: usize,
}

/// Le binaire du module, compilé une fois.
pub struct Module {
    plugin: CompiledPlugin,
    gateway: UserData<Gateway>,
}

extism::host_fn!(portaki_host_dispatch(gateway: Gateway; request: String) -> String {
    let gateway = gateway.get()?;
    let mut gateway = gateway.lock().unwrap();
    Ok(answer(&mut gateway, &serde_json::from_str(&request)?).to_string())
});

/// Les opérations que les trois modules mesurés appellent ; une autre échoue en la nommant.
fn answer(gateway: &mut Gateway, request: &Value) -> Value {
    gateway.calls += 1;
    let host = &gateway.host;
    let arg = |key: &str| request["args"][key].as_str().unwrap_or_default();
    let op = request["op"].as_str().unwrap_or_default();
    let result = match op {
        "i18n.translate" => host
            .i18n_translate(arg("key"), arg("varsJson"))
            .map(|text| json!({ "text": text })),
        "time.now" => host.time_now_iso().map(|iso| json!({ "iso": iso })),
        "random.bytes" => host
            .random_bytes(request["args"]["len"].as_u64().unwrap_or(0) as usize)
            .map(|bytes| json!({ "bytes": BASE64.encode(bytes) })),
        "kv.get" => host.kv_get(arg("key")).map(|value| match value {
            Some(value) => json!({ "value": BASE64.encode(value) }),
            None => json!({}),
        }),
        "kv.set" => host
            .kv_set(
                arg("key"),
                &BASE64.decode(arg("value")).unwrap_or_default(),
                None,
            )
            .map(|()| json!({})),
        "connector.call" => host
            .connector_call(arg("connectorId"), arg("operation"), arg("argsJson"))
            .map(|json| json!({ "json": json })),
        "module.status" => host.module_status().map(|status| {
            json!({
                "active": status.active,
                "workspaceEnabled": status.workspace_enabled,
                "incomplete": status.incomplete,
                "requiresConfig": status.requires_config,
                "missingRequiredKeys": status.missing_required_keys,
            })
        }),
        "files.read" => Ok(json!({ "content": BASE64.encode(&gateway.file) })),
        "email.send" | "log" => Ok(json!({})),
        _ => panic!("support/budget.rs does not answer `{op}`"),
    };
    match result {
        Ok(result) => json!({ "ok": true, "result": result }),
        Err(error) => json!({ "ok": false, "error": "host_error", "message": error.to_string() }),
    }
}

impl Module {
    /// Compile le module comme `portaki build --release`, depuis son dossier : son
    /// `.cargo/config.toml` porte les options du binaire.
    pub fn build(module_root: &str, crate_name: &str) -> Self {
        let built = Command::new(env!("CARGO"))
            .args(["build", "--locked", "--release", "--lib"])
            .args(["--target", "wasm32-unknown-unknown"])
            .current_dir(module_root)
            .env_remove("CARGO_TARGET_DIR")
            .status()
            .expect("cargo");
        assert!(built.success(), "le module ne compile pas en wasm32");
        let wasm = std::fs::read(Path::new(module_root).join(format!(
            "target/wasm32-unknown-unknown/release/{crate_name}.wasm"
        )))
        .expect("binaire du module");
        let gateway = UserData::new(Gateway {
            host: MockContextBuilder::default().build().1,
            file: Vec::new(),
            calls: 0,
        });
        // La limite est au-dessus du budget : un dépassement se lit en chiffres, pas en panne.
        let builder = PluginBuilder::new(Manifest::new([Wasm::data(wasm)]).with_memory_max(2048))
            .with_wasi(false)
            .with_fuel_limit(FUEL * 20)
            .with_function(
                "portaki_host_dispatch",
                [PTR],
                [PTR],
                gateway.clone(),
                portaki_host_dispatch,
            );
        Self {
            plugin: CompiledPlugin::new(builder).expect("module chargé"),
            gateway,
        }
    }

    /// Joue une surface (`render_host_main`) ou une query (`publishReadiness`) dans une instance
    /// neuve. `file` est ce que l'hôte sert pour toute référence de fichier.
    pub fn call(
        &self,
        sample: MockContextBuilder,
        operation: &str,
        params: Value,
        file: &str,
    ) -> Call {
        let (context, host) = sample.build();
        *self.gateway.get().unwrap().lock().unwrap() = Gateway {
            host,
            file: file.as_bytes().to_vec(),
            calls: 0,
        };
        let property = &context.property;
        let stay = context.stay.as_ref();
        let request = json!({
            "query": operation,
            "params": params,
            "context": {
                "moduleId": context.module_id,
                "moduleVersion": context.module_version,
                "propertyId": context.property_id,
                "caller": if context.guest.is_some() { "guest" } else { "host" },
                "scopes": context.capabilities.iter().map(|c| &c.id).collect::<Vec<_>>(),
                "locale": context.locale,
                "propertyTimezone": context.timezone,
                "propertyLang": context.property_lang,
                "configJson": json!({
                    "name": property.name,
                    "address": property.address,
                    "country": property.country,
                    "lat": property.coordinates.as_ref().map(|point| point.lat),
                    "lng": property.coordinates.as_ref().map(|point| point.lng),
                }).to_string(),
                "moduleConfig": context.module_config.unwrap_or(json!({})),
                "stayId": stay.map(|stay| stay.stay_id),
                "checkinAt": stay.and_then(|stay| stay.checkin_at),
                "checkoutAt": stay.and_then(|stay| stay.checkout_at),
            }
        });
        let mut plugin = Plugin::new_from_compiled(&self.plugin).expect("instance");
        let output = plugin
            .call::<String, String>("portaki_query", request.to_string())
            .map(|output| serde_json::from_str(&output).expect("réponse JSON"))
            .map_err(|error| format!("{error:#}"));
        Call {
            fuel: plugin.fuel_consumed().unwrap_or(u64::MAX),
            host_calls: self.gateway.get().unwrap().lock().unwrap().calls,
            output,
        }
    }
}

impl Call {
    /// Échoue, chiffres à l'appui, quand la plateforme aurait arrêté l'appel.
    pub fn within_budget(self, what: &str) -> Value {
        assert!(
            self.fuel < FUEL && self.host_calls <= HOST_CALLS,
            "{what} : {} M instructions sur {}, {} appels à l'hôte sur {HOST_CALLS}",
            self.fuel / 1_000_000,
            FUEL / 1_000_000,
            self.host_calls,
        );
        self.output
            .unwrap_or_else(|error| panic!("{what} : {error}"))
    }
}
