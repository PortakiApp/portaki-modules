//! Host configuration, held by the platform (`#[portaki_sdk::config]`).

use portaki_sdk::bundle_text;
use std::collections::BTreeSet;

use portaki_sdk::config::check;
use portaki_sdk::contracts::i18n::I18nText;
use portaki_sdk::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// The keys are the names of the host form fields: the platform takes `updateConfig` itself.
// Pas d'`Eq` : un point d'apport porte des coordonnées, et deux flottants ne se comparent pas par
// égalité totale. `PartialEq` suffit partout où la configuration est comparée.
#[portaki_sdk::config(legacy = legacy)]
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct ModuleConfig {
    /// Les bacs du logement. Plus obligatoires : un gîte rural n'a pas de ramassage devant la
    /// porte, seulement des points d'apport (§3.2). La porte de publication est passée dans
    /// `publishReadiness`, qui sait dire « des bacs **ou** un point d'apport » — ce qu'un
    /// `required` sur un champ ne peut pas exprimer.
    /// Ramassage devant le logement. Absent : oui — c'est le cas courant, et un hôte d'avant ce
    /// réglage avait des jours ou une phrase de collecte. Faux : zone rurale, pas de bandeau.
    #[field(label = "host.hasCollection.label")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_collection: Option<bool>,
    /// Quand sortir les bacs : `evening`, `before7` ou `before9` ([`PUT_OUT`]).
    #[field(
        kind = "select",
        options = ["evening", "before7", "before9"],
        label = "host.putOut.label",
        visible_when = "has_collection=true",
    )]
    pub put_out: String,
    #[field(label = "config.bins")]
    pub bins: Vec<BinRow>,
    /// La phrase que l'hôte a écrite. Conservée : elle s'affiche tant qu'aucun jour n'est coché, et
    /// reste en second sous le jour calculé — elle dit souvent ce que des cases ne disent pas
    /// (« avant 7 h », « bac vert la semaine paire »).
    #[field(
        label = "host.collectionNote.label",
        visible_when = "has_collection=true"
    )]
    pub collection_schedule: I18nText,
    /// Les jours de collecte, un champ par jour (§2.7). Sept booléens plutôt qu'une liste : le
    /// formulaire hôte envoie des champs plats, et une liste de chaînes n'a pas de ligne à
    /// fusionner — elle ne reviendrait jamais de l'enregistrement.
    #[field(
        label = "host.collection.day.mon",
        visible_when = "has_collection=true"
    )]
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub collects_mon: bool,
    #[field(
        label = "host.collection.day.tue",
        visible_when = "has_collection=true"
    )]
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub collects_tue: bool,
    #[field(
        label = "host.collection.day.wed",
        visible_when = "has_collection=true"
    )]
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub collects_wed: bool,
    #[field(
        label = "host.collection.day.thu",
        visible_when = "has_collection=true"
    )]
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub collects_thu: bool,
    #[field(
        label = "host.collection.day.fri",
        visible_when = "has_collection=true"
    )]
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub collects_fri: bool,
    #[field(
        label = "host.collection.day.sat",
        visible_when = "has_collection=true"
    )]
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub collects_sat: bool,
    #[field(
        label = "host.collection.day.sun",
        visible_when = "has_collection=true"
    )]
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub collects_sun: bool,
    /// La consigne de sortie : où et quand poser le bac dehors. Mise en avant quand le voyageur
    /// part la veille d'une collecte, puisque c'est le seul moment où il doit agir avant de partir.
    #[field(label = "host.takeout.label")]
    pub takeout_note: I18nText,
    /// Une tâche « Sortir les bacs » dans À venir, la veille de chaque collecte (spec Tri §1) :
    /// pour l'hôte qui sort les bacs lui-même. Voir `crate::tasks`.
    #[field(label = "host.hostReminder.label")]
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub host_reminder: bool,
    /// Les points d'apport, quand les déchets ne se sortent pas devant la porte (§3.2).
    /// Jamais copiés d'un logement à l'autre (§6) : un point sans sa position n'en est pas un.
    #[field(local, label = "config.dropoffPoints")]
    pub dropoff_points: Vec<DropoffRow>,
    /// Le composteur. Quatre champs plats plutôt qu'une structure imbriquée : le formulaire hôte
    /// envoie des noms plats, et `bins` est la seule forme imbriquée dont la fusion est éprouvée.
    #[field(label = "host.compost.enabled")]
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub compost_enabled: bool,
    #[field(
        local,
        label = "host.compost.location",
        visible_when = "compost_enabled=true"
    )]
    pub compost_location: I18nText,
    /// Un élément par ligne.
    #[field(label = "host.compost.accepted", visible_when = "compost_enabled=true")]
    pub compost_accepted: I18nText,
    /// Un élément par ligne.
    #[field(label = "host.compost.refused", visible_when = "compost_enabled=true")]
    pub compost_refused: I18nText,
    /// Le chemin jusqu'au local poubelles, une étape par ligne (§2.7).
    ///
    /// Numérotées chez le voyageur : un local derrière une haie, une porte grise et un bac à
    /// couvercle jaune se suivent, et une phrase unique les mélange.
    /// Le bloc « Le local ». Absent : présent dès qu'un hôte d'avant ce réglage en avait rempli
    /// une ligne.
    #[field(label = "host.binRoom.enabled")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bin_room_enabled: Option<bool>,
    /// Où se trouve le local — la ligne en gras du bloc.
    #[field(
        local,
        label = "host.binRoom.where",
        visible_when = "bin_room_enabled=true"
    )]
    pub bin_room_where: I18nText,
    #[field(label = "host.binRoom.label", visible_when = "bin_room_enabled=true")]
    pub bin_room_steps: I18nText,
    /// L'épingle du local (spec Tri §2.3) : un repère sur la Carte du livret. Le sélecteur de
    /// carte l'envoie en texte (`"43.5"`) ou en nombre.
    #[field(
        local,
        label = "host.binRoom.position",
        visible_when = "bin_room_enabled=true"
    )]
    #[serde(
        default,
        deserialize_with = "coord",
        skip_serializing_if = "Option::is_none"
    )]
    pub bin_room_lat: Option<f64>,
    #[field(
        local,
        label = "host.binRoom.position",
        visible_when = "bin_room_enabled=true"
    )]
    #[serde(
        default,
        deserialize_with = "coord",
        skip_serializing_if = "Option::is_none"
    )]
    pub bin_room_lng: Option<f64>,
    /// L'adresse telle que le sélecteur l'a résolue, pour la relire dans le formulaire.
    #[field(
        local,
        label = "host.binRoom.position",
        visible_when = "bin_room_enabled=true"
    )]
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub bin_room_address: String,
    /// Le code de la porte du local, s'il y en a une (§2.7).
    ///
    /// Un secret « comme Accès » (spec Tri §2.3) : chiffré au repos, masqué chez le voyageur
    /// jusqu'au moment que le calendrier d'Accès partage (`access.reveal_schedule`, la veille de
    /// l'arrivée à 16 h sans lui — voir `guest::load`), copiable ensuite parce qu'on le lit devant
    /// un digicode.
    ///
    /// Un code enregistré en clair avant ce marquage reste lisible : la plateforme ne déchiffre
    /// que les valeurs préfixées `enc:v1:`, rend les autres telles quelles et les scelle à la
    /// prochaine écriture.
    #[field(
        secret,
        local,
        reveal(guest_pre_arrival, guest_stay),
        label = "host.binRoom.code"
    )]
    pub bin_room_code: String,
    /// Les heures d'ouverture du local : « 7 h – 21 h », « fermé le dimanche ».
    ///
    /// Du texte et non deux heures : un local fermé le dimanche n'a pas d'horaire à comparer, et
    /// c'est ce qu'un gardien affiche sur sa porte.
    #[field(
        label = "host.binRoom.hours.legacy",
        visible_when = "bin_room_enabled=true"
    )]
    pub bin_room_hours: I18nText,
    /// Les heures d'accès en plage, `07:00-21:00` (spec Tri §2.3) : ce que `TimeRange` envoie. La
    /// phrase de [`Self::bin_room_hours`] reste lue tant que la plage est vide.
    #[field(label = "host.binRoom.hours", visible_when = "bin_room_enabled=true")]
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub bin_room_hours_range: String,
}

/// Le premier texte trop long, toutes langues confondues.
fn too_long(value: &I18nText, max: usize) -> Option<I18nText> {
    value
        .by_language()
        .find_map(|(_, text)| check::max_chars(text, max))
}

/// La première ligne trop longue d'un texte « un élément par ligne », toutes langues confondues.
fn line_too_long(value: &I18nText, max: usize) -> Option<I18nText> {
    value
        .by_language()
        .find_map(|(_, text)| text.lines().find_map(|line| check::max_chars(line, max)))
}

/// La première lettre en capitale : « yellow bin » en tête de rangée devient « Yellow bin ».
/// `{var}` of each language of `text` filled with `value` in that same language, in lowercase
/// (« Bac jaune », « Yellow bin »).
fn with_text(mut text: I18nText, var: &str, value: &I18nText) -> I18nText {
    let placeholder = format!("{{{var}}}");
    let fill = |lang: &str, template: &mut String| {
        *template = template.replace(&placeholder, &value.get(lang).to_lowercase());
    };
    fill("fr", &mut text.fr);
    fill("en", &mut text.en);
    for (lang, template) in &mut text.others {
        fill(lang, template);
    }
    text
}

pub fn capitalized(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// Une plage `HH:MM-HH:MM`, ce que `TimeRange` envoie, en ses deux heures.
fn parse_range(raw: &str) -> Option<(&str, &str)> {
    let (from, until) = raw.trim().split_once('-')?;
    let hour = |value: &str| {
        let (h, m) = value.split_once(':')?;
        (h.len() == 2 && m.len() == 2).then_some(())?;
        let (h, m): (u32, u32) = (h.parse().ok()?, m.parse().ok()?);
        (h < 24 && m < 60).then_some(())
    };
    let (from, until) = (from.trim(), until.trim());
    hour(from)?;
    hour(until)?;
    Some((from, until))
}

/// Une coordonnée en nombre ou en texte, comme le sélecteur de carte l'envoie.
fn coord<'de, D>(deserializer: D) -> std::result::Result<Option<f64>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Ok(match Value::deserialize(deserializer)? {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().parse().ok(),
        _ => None,
    })
}

/// The old KV blob: the bins as a JSON string, `bins_json`, before the form slots; each bin's
/// `items` as a list of per-language texts.
fn legacy(mut old: Value) -> Value {
    if let Some(object) = old.as_object_mut() {
        map_legacy(object);
    }
    old
}

fn map_legacy(old: &mut Map<String, Value>) {
    let listed = old
        .remove("bins_json")
        .and_then(|raw| serde_json::from_str::<Value>(raw.as_str()?).ok());
    let held = old
        .get("bins")
        .and_then(Value::as_array)
        .is_some_and(|rows| !rows.is_empty());
    if let (Some(bins), false) = (listed, held) {
        old.insert("bins".into(), bins);
    }
    for row in old
        .get_mut("bins")
        .and_then(Value::as_array_mut)
        .into_iter()
        .flatten()
        .filter_map(Value::as_object_mut)
    {
        if let Some(Value::Array(items)) = row.get("items") {
            let items = joined_lines(items);
            row.insert("items".into(), items);
        }
    }
}

/// A list of per-language texts as one text per language, one line each — an item missing in a
/// language falls back as it did when shown alone.
fn joined_lines(lines: &[Value]) -> Value {
    let lines: Vec<I18nText> = lines
        .iter()
        .filter_map(|line| serde_json::from_value(line.clone()).ok())
        .collect();
    let languages: BTreeSet<&str> = lines
        .iter()
        .flat_map(|line| {
            ["fr", "en"]
                .into_iter()
                .chain(line.others.keys().map(String::as_str))
        })
        .collect();
    let by_language: Map<String, Value> = languages
        .into_iter()
        .map(|language| {
            let text = lines
                .iter()
                .map(|line| line.get(language).trim())
                .filter(|line| !line.is_empty())
                .collect::<Vec<_>>()
                .join("\n");
            (language.to_string(), Value::String(text))
        })
        .collect();
    Value::Object(by_language)
}

impl ModuleConfig {
    pub fn is_empty(&self) -> bool {
        self.parse_bins().is_empty()
            && self.collection_schedule.is_blank()
            && self.collection_days().is_empty()
            && self.takeout_note.is_blank()
            && self.parse_dropoff_points().is_empty()
            && !self.has_compost()
            && !self.has_bin_room()
    }

    /// L'hôte a dit quelque chose du local : son chemin, son code ou ses heures.
    ///
    /// Le local comptait pour rien dans [`Self::is_empty`] : un hôte qui n'avait rempli que le
    /// chemin jusqu'au local n'obtenait aucune carte, et le module se taisait sur ce qu'il savait.
    pub fn has_bin_room(&self) -> bool {
        self.bin_room_enabled
            .unwrap_or_else(|| self.bin_room_filled())
    }

    fn bin_room_filled(&self) -> bool {
        !self.bin_room_where.is_blank()
            || !self.bin_room_steps.is_blank()
            || !self.bin_room_code.trim().is_empty()
            || !self.bin_room_hours.is_blank()
            || !self.bin_room_hours_range.trim().is_empty()
    }

    /// Ramassage devant le logement ; oui sans choix enregistré.
    pub fn has_collection(&self) -> bool {
        self.has_collection.unwrap_or(true)
    }

    /// Quand sortir les bacs, dans la liste ; la veille au soir sans choix.
    pub fn put_out(&self) -> &'static str {
        PUT_OUT
            .iter()
            .find(|key| **key == self.put_out.trim())
            .unwrap_or(&PUT_OUT[0])
    }

    /// Ce qui ne va pas, champ par champ (`bins.<i>.title`…) — sous le champ dans le formulaire,
    /// et dans `publishReadiness`, pour que les deux disent la même chose.
    pub fn problems(&self) -> Vec<(String, I18nText)> {
        #[cfg(test)]
        tests::JUDGED.with(|judged| judged.set(judged.get() + 1));
        let mut problems: Vec<(String, I18nText)> = Vec::new();
        let mut push = |field: String, error: Option<I18nText>| {
            if let Some(error) = error {
                problems.push((field, error));
            }
        };
        let bins = self.bins.iter().filter(|bin| !bin.is_blank()).count();
        push(
            "bins".into(),
            (bins > MAX_BINS).then(|| bundle_text!("host.bins.tooMany")),
        );
        for (index, bin) in self.bins.iter().enumerate() {
            if bin.is_blank() {
                continue;
            }
            // Sans nom, le bac s'appelle « Bac {couleur} » (§2.2) : rien à exiger.
            push(
                format!("bins.{index}.title"),
                too_long(&bin.title, BIN_TITLE_MAX),
            );
            push(
                format!("bins.{index}.items"),
                bin.items
                    .is_blank()
                    .then(|| bundle_text!("host.bin.items.required")),
            );
        }

        if self.has_bin_room() {
            push(
                "bin_room_where".into(),
                if self.bin_room_where.is_blank() {
                    Some(bundle_text!("host.binRoom.where.required"))
                } else {
                    too_long(&self.bin_room_where, WHERE_MAX)
                },
            );
            let code = self.bin_room_code.trim().chars().count();
            push(
                "bin_room_code".into(),
                (code > 0 && !(CODE_MIN..=CODE_MAX).contains(&code))
                    .then(|| bundle_text!("host.binRoom.code.length")),
            );
            push(
                "bin_room_hours_range".into(),
                match self.bin_room_hours_range.trim() {
                    "" => None,
                    raw => match parse_range(raw) {
                        None => Some(bundle_text!("host.binRoom.hours.format")),
                        Some((from, until)) if from == until => {
                            Some(bundle_text!("host.binRoom.hours.same"))
                        }
                        Some(_) => None,
                    },
                },
            );
        }

        let points = self.dropoff_points.iter().filter(|p| !p.is_blank()).count();
        push(
            "dropoff_points".into(),
            (points > MAX_DROPOFF_POINTS).then(|| bundle_text!("host.dropoff.tooMany")),
        );
        for (index, point) in self.dropoff_points.iter().enumerate() {
            if point.is_blank() {
                continue;
            }
            push(
                format!("dropoff_points.{index}.title"),
                if point.title.is_blank() {
                    Some(bundle_text!("host.dropoff.title.required"))
                } else {
                    too_long(&point.title, DROPOFF_TITLE_MAX)
                },
            );
            push(
                format!("dropoff_points.{index}.lat"),
                point
                    .coordinates()
                    .is_none()
                    .then(|| bundle_text!("host.dropoff.position.required")),
            );
            push(
                format!("dropoff_points.{index}.accepts_household"),
                point
                    .accepted_keys()
                    .is_empty()
                    .then(|| bundle_text!("host.dropoff.accepts.required")),
            );
        }

        if self.compost_enabled {
            push(
                "compost_location".into(),
                if self.compost_location.is_blank() {
                    Some(bundle_text!("host.compost.location.required"))
                } else {
                    too_long(&self.compost_location, WHERE_MAX)
                },
            );
        }
        problems
    }

    /// Ce qui avertit sans bloquer, champ par champ : les bornes posées après coup sur des données
    /// déjà enregistrées, et les épingles loin du logement (`home`). Un texte trop long reste
    /// publiable — le refuser bloquerait un hôte qui n'a rien changé.
    pub fn warnings(&self, home: Option<GeoPoint>) -> Vec<(String, I18nText)> {
        let mut out: Vec<(String, I18nText)> = Vec::new();
        let mut push = |field: String, warning: Option<I18nText>| {
            if let Some(warning) = warning {
                out.push((field, warning));
            }
        };
        let far = |lat: f64, lng: f64, km: f64| {
            home.is_some_and(|home| !check::within_km(lat, lng, home.lat, home.lng, km))
        };

        if self.has_collection() {
            push(
                "collection_schedule".into(),
                too_long(&self.collection_schedule, NOTE_MAX),
            );
        }
        push(
            "takeout_note".into(),
            too_long(&self.takeout_note, NOTE_MAX),
        );
        for (index, bin) in self.bins.iter().enumerate() {
            if bin.is_blank() {
                continue;
            }
            push(
                format!("bins.{index}.items"),
                too_long(&bin.items, LINE_MAX),
            );
            push(format!("bins.{index}.note"), too_long(&bin.note, LINE_MAX));
        }
        if self.has_bin_room() {
            let steps = self
                .bin_room_steps
                .by_language()
                .map(|(_, text)| text.lines().filter(|l| !l.trim().is_empty()).count())
                .max()
                .unwrap_or(0);
            push(
                "bin_room_steps".into(),
                if steps > MAX_BIN_ROOM_STEPS {
                    Some(bundle_text!("host.binRoom.steps.tooMany"))
                } else {
                    line_too_long(&self.bin_room_steps, LINE_MAX)
                },
            );
            push(
                "bin_room_lat".into(),
                self.bin_room_position()
                    .filter(|(lat, lng)| far(*lat, *lng, BIN_ROOM_RADIUS_KM))
                    .map(|_| bundle_text!("host.binRoom.position.far")),
            );
        }
        for (index, point) in self.dropoff_points.iter().enumerate() {
            if point.is_blank() {
                continue;
            }
            push(
                format!("dropoff_points.{index}.note"),
                too_long(&point.note, LINE_MAX),
            );
            push(
                format!("dropoff_points.{index}.lat"),
                point
                    .coordinates()
                    .filter(|(lat, lng)| far(*lat, *lng, DROPOFF_RADIUS_KM))
                    .map(|_| bundle_text!("host.dropoff.position.far")),
            );
        }
        if self.compost_enabled {
            push(
                "compost_accepted".into(),
                line_too_long(&self.compost_accepted, COMPOST_LINE_MAX),
            );
            push(
                "compost_refused".into(),
                line_too_long(&self.compost_refused, COMPOST_LINE_MAX),
            );
        }
        out
    }

    /// L'épingle du local, quand le sélecteur en a posé une.
    pub fn bin_room_position(&self) -> Option<(f64, f64)> {
        Some((self.bin_room_lat?, self.bin_room_lng?))
    }

    /// La configuration et ses erreurs, jugées une fois : le formulaire les relit à chaque champ.
    pub fn checked(self) -> CheckedConfig {
        let problems = self.problems();
        CheckedConfig {
            config: self,
            problems,
        }
    }

    /// The named dropoff rows, for the guest: the form sends its slots, blank ones included.
    pub fn parse_dropoff_points(&self) -> Vec<DropoffRow> {
        self.dropoff_points
            .iter()
            .filter(|point| !point.is_blank())
            .take(MAX_DROPOFF_POINTS)
            .cloned()
            .collect()
    }

    /// Un point nommé sans rien d'accepté : l'hôte a commencé une ligne et ne l'a pas finie. Le
    /// module ne peut pas refuser l'enregistrement — la plateforme tient la configuration — donc
    /// c'est la porte de publication qui le dit.
    pub fn dropoff_points_missing_accepts(&self) -> usize {
        self.parse_dropoff_points()
            .iter()
            .filter(|point| point.accepted_keys().is_empty())
            .count()
    }

    /// Le composteur n'existe que si l'hôte l'a activé **et** dit où il est : une case cochée sans
    /// emplacement enverrait le voyageur chercher dans le jardin.
    pub fn has_compost(&self) -> bool {
        self.compost_enabled && !self.compost_location.is_blank()
    }

    /// Les jours cochés, `mon` … `sun`, dans l'ordre de la semaine.
    /// Les jours de collecte : ceux du logement et ceux de chaque bac, dans l'ordre de la
    /// semaine — le bandeau annonce la prochaine collecte, quel que soit le bac.
    pub fn collection_days(&self) -> Vec<String> {
        let bins = self.parse_bins();
        self.global_days()
            .into_iter()
            .filter(|(day, ticked)| {
                *ticked
                    || bins
                        .iter()
                        .any(|bin| bin.days.iter().any(|d| d.trim() == *day))
            })
            .map(|(day, _)| day.to_string())
            .collect()
    }

    /// Les jours cochés pour tout le logement, d'avant les jours par bac, `mon` … `sun`.
    pub fn global_days(&self) -> [(&'static str, bool); 7] {
        [
            ("mon", self.collects_mon),
            ("tue", self.collects_tue),
            ("wed", self.collects_wed),
            ("thu", self.collects_thu),
            ("fri", self.collects_fri),
            ("sat", self.collects_sat),
            ("sun", self.collects_sun),
        ]
    }

    /// Le premier bac sans jour de collecte quand le logement n'en a pas non plus, pour
    /// l'avertissement « Le bac jaune n'a pas de jour de collecte. » (§3).
    pub fn bin_without_days(&self) -> Option<BinRow> {
        if !self.has_collection() || self.global_days().iter().any(|(_, ticked)| *ticked) {
            return None;
        }
        self.parse_bins()
            .into_iter()
            .find(|bin| bin.days.is_empty())
    }

    /// The filled rows, for the guest: the form sends its slots, blank ones included. A bin
    /// without a name but with a content is one: it is called « Bac {couleur} » (§2.2).
    pub fn parse_bins(&self) -> Vec<BinRow> {
        self.bins
            .iter()
            .filter(|b| !b.is_blank())
            .cloned()
            .collect()
    }

    /// Les heures d'accès au local, `07:00 – 21:00` ; la phrase d'avant la plage sinon.
    pub fn bin_room_hours(&self, locale: &str) -> String {
        match parse_range(&self.bin_room_hours_range) {
            Some((from, until)) => format!("{from} – {until}"),
            None => self.bin_room_hours.get(locale).trim().to_string(),
        }
    }
}

/// [`ModuleConfig::checked`].
pub struct CheckedConfig {
    config: ModuleConfig,
    problems: Vec<(String, I18nText)>,
}

impl CheckedConfig {
    /// Le message à afficher sous `field`, s'il y en a un.
    pub fn error_of(&self, field: &str) -> Option<&I18nText> {
        self.problems
            .iter()
            .find(|(name, _)| name == field)
            .map(|(_, error)| error)
    }
}

impl std::ops::Deref for CheckedConfig {
    type Target = ModuleConfig;

    fn deref(&self) -> &ModuleConfig {
        &self.config
    }
}

/// A bin. The form sends `title`, `items` and `color` (and `id`); the platform keeps the other
/// languages.
#[portaki_sdk::params]
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct BinRow {
    #[serde(skip_serializing_if = "String::is_empty")]
    pub id: String,
    pub title: I18nText,
    /// One item per line.
    pub items: I18nText,
    /// Où le bac se trouve dans le logement — « Sous l'évier », « Placard de l'entrée ».
    ///
    /// Le voyageur cherche la poubelle avant de chercher comment trier (§2.7) ; sans cette ligne,
    /// le livret disait quoi mettre dedans sans dire où elle était.
    #[serde(default, skip_serializing_if = "I18nText::is_blank")]
    pub location: I18nText,
    /// La consigne du bac — « Pas de verre » —, en légende sous le bac (spec Tri §2.2).
    #[serde(default, skip_serializing_if = "I18nText::is_blank")]
    pub note: I18nText,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Les jours de collecte de ce bac, `mon` … `sun` (spec Tri §2.2) : un choix multiple.
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "days_list"
    )]
    pub days: Vec<String>,
}

/// Une liste de jours, en tableau ou en texte : un dashboard d'avant le choix multiple envoie
/// la valeur cochée seule (`"tue"`), ou du JSON en chaîne. Refuser la chaîne ferait refuser toute
/// la configuration, et le module rendrait son état d'erreur partout.
fn days_list<'de, D>(deserializer: D) -> std::result::Result<Vec<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Ok(match Value::deserialize(deserializer)? {
        Value::Array(items) => items
            .into_iter()
            .filter_map(|item| item.as_str().map(str::to_string))
            .collect(),
        Value::String(text) => serde_json::from_str::<Vec<String>>(&text).unwrap_or_else(|_| {
            text.split(',')
                .map(|day| day.trim().to_string())
                .filter(|day| !day.is_empty())
                .collect()
        }),
        _ => Vec::new(),
    })
}

impl BinRow {
    /// La teinte du bac ; gris sans teinte connue (§9 cas 6 : « pastille grise + nom »).
    pub fn color_key(&self) -> &'static str {
        bin_color_name(self.color.as_deref()).unwrap_or("grey")
    }

    /// Le nom du bac en français et en anglais, « Bac {couleur} » sans nom (§2.2).
    pub fn name_text(&self) -> I18nText {
        if !self.title.is_blank() {
            return self.title.clone();
        }
        let mut name = with_text(
            bundle_text!("bin.defaultName"),
            "color",
            &bundle_text!(&format!("host.bin.color.{}", self.color_key())),
        );
        for text in [&mut name.fr, &mut name.en]
            .into_iter()
            .chain(name.others.values_mut())
        {
            *text = capitalized(text);
        }
        name
    }

    /// « Le bac jaune n'a pas de jour de collecte. » (§3) : sous la liste des bacs, et dans
    /// `publishReadiness`, pour que les deux disent la même chose.
    pub fn no_days_warning(&self) -> I18nText {
        with_text(
            bundle_text!("publish.days.bin"),
            "color",
            &bundle_text!(&format!("host.bin.color.{}", self.color_key())),
        )
    }

    /// Nothing the form shows but a color: a slot the host left (or emptied).
    pub fn is_blank(&self) -> bool {
        self.title.is_blank() && self.items.is_blank()
    }

    /// The non-blank items in `locale`.
    pub fn items(&self, locale: &str) -> Vec<String> {
        self.items
            .get(locale)
            .lines()
            .map(str::trim)
            .filter(|item| !item.is_empty())
            .map(String::from)
            .collect()
    }
}

/// Au plus dix points d'apport, et dix lignes par liste du composteur (§10). Des constantes du
/// module : une borne n'est pas un réglage, et elle ne doit jamais arriver par le formulaire.
pub const MAX_DROPOFF_POINTS: usize = 10;

/// Combien de bacs la configuration accepte (§2.2).
pub const MAX_BINS: usize = 12;

/// Quand sortir les bacs, la veille au soir d'abord : c'est le défaut (§2.1).
pub const PUT_OUT: [&str; 3] = ["evening", "before7", "before9"];

/// Longueurs et bornes des champs (§2.2 à §2.5).
const BIN_TITLE_MAX: usize = 30;
const WHERE_MAX: usize = 120;
const DROPOFF_TITLE_MAX: usize = 60;
const CODE_MIN: usize = 3;
const CODE_MAX: usize = 12;
pub const MAX_COMPOST_LINES: usize = 10;
/// Les bornes qui avertissent sans bloquer (§2.1 à §2.5) : elles s'appliquent à des
/// configurations déjà publiées.
const NOTE_MAX: usize = 200;
const LINE_MAX: usize = 120;
const COMPOST_LINE_MAX: usize = 60;
pub const MAX_BIN_ROOM_STEPS: usize = 5;
const BIN_ROOM_RADIUS_KM: f64 = 0.5;
const DROPOFF_RADIUS_KM: f64 = 20.0;

/// Un nombre, ou le texte qu'un formulaire envoie à sa place (`"8"`, `"2,6"`) ; vide ou illisible :
/// rien. Refuser le texte ferait refuser toute la configuration, et le module ne s'afficherait plus.
fn lenient_number<'de, D>(deserializer: D) -> std::result::Result<Option<f64>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Ok(match serde_json::Value::deserialize(deserializer)? {
        serde_json::Value::Number(value) => value.as_f64(),
        serde_json::Value::String(value) => value.trim().replace(',', ".").parse().ok(),
        _ => None,
    }
    .filter(|value: &f64| value.is_finite()))
}

/// Un point d'apport : un conteneur de quartier, le plus souvent sur un parking.
///
/// Ce qu'il accepte est quatre booléens et non une liste : le formulaire hôte envoie des champs
/// plats, et c'est le raisonnement déjà appliqué aux jours de collecte — une liste de chaînes n'a
/// pas de ligne à fusionner et ne reviendrait jamais de l'enregistrement.
#[portaki_sdk::params]
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct DropoffRow {
    #[serde(skip_serializing_if = "String::is_empty")]
    pub id: String,
    pub title: I18nText,
    /// L'adresse telle que le sélecteur l'a résolue, pour la relire dans le formulaire.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    #[serde(
        deserialize_with = "lenient_number",
        skip_serializing_if = "Option::is_none"
    )]
    pub lat: Option<f64>,
    #[serde(
        deserialize_with = "lenient_number",
        skip_serializing_if = "Option::is_none"
    )]
    pub lng: Option<f64>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub accepts_household: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub accepts_packaging: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub accepts_glass: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub accepts_paper: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub accepts_textile: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub accepts_batteries: bool,
    pub note: I18nText,
}

impl DropoffRow {
    /// Rien que le formulaire montre : un emplacement que l'hôte a laissé (ou vidé).
    pub fn is_blank(&self) -> bool {
        self.title.is_blank() && self.coordinates().is_none()
    }

    /// La position du point, quand le sélecteur en a posé une.
    pub fn coordinates(&self) -> Option<(f64, f64)> {
        Some((self.lat?, self.lng?))
    }

    /// Les clés i18n de ce qu'il accepte, dans l'ordre du formulaire.
    pub fn accepted_keys(&self) -> Vec<&'static str> {
        [
            ("waste.household", self.accepts_household),
            ("waste.packaging", self.accepts_packaging),
            ("waste.glass", self.accepts_glass),
            ("waste.paper", self.accepts_paper),
            ("waste.textile", self.accepts_textile),
            ("waste.batteries", self.accepts_batteries),
        ]
        .into_iter()
        .filter(|(_, ticked)| *ticked)
        .map(|(key, _)| key)
        .collect()
    }
}

/// The bin tints the host can pick — each one a [`Swatch`] the booklet resolves in its theme.
///
/// A name, never a hex: the yellow bin is yellow because the municipality says so, but which
/// yellow is the shell's call — its palette, a dark theme, contrast.
pub const BIN_SWATCHES: [(&str, Swatch); 8] = [
    ("yellow", Swatch::Yellow),
    ("green", Swatch::Green),
    ("blue", Swatch::Blue),
    ("brown", Swatch::Brown),
    ("grey", Swatch::Grey),
    ("black", Swatch::Black),
    ("white", Swatch::White),
    ("red", Swatch::Red),
];

/// The hex values stored before swatches, read back as the tint they stood for.
const LEGACY_HEX: [(&str, &str); 4] = [
    ("#f4c020", "yellow"),
    ("#3a8a4d", "green"),
    ("#8b5a2b", "brown"),
    ("#8b949e", "grey"),
];

/// The canonical tint name for a stored or submitted value — `None` for anything else.
///
/// Accepts the names the host select sends, `gray`, and the hex strings earlier versions
/// stored, so configurations saved before swatches keep their dots.
pub fn bin_color_name(value: Option<&str>) -> Option<&'static str> {
    let value = value?.trim().to_ascii_lowercase();
    let value = if value == "gray" {
        "grey".to_string()
    } else {
        value
    };
    LEGACY_HEX
        .iter()
        .find(|(hex, _)| *hex == value)
        .map(|(_, name)| *name)
        .or_else(|| {
            BIN_SWATCHES
                .iter()
                .find(|(name, _)| *name == value)
                .map(|(name, _)| *name)
        })
}

/// The swatch a bin's dot takes, if its color is one the booklet knows.
pub fn bin_swatch(value: Option<&str>) -> Option<Swatch> {
    let name = bin_color_name(value)?;
    BIN_SWATCHES
        .iter()
        .find(|(candidate, _)| *candidate == name)
        .map(|(_, swatch)| *swatch)
}

#[cfg(test)]
mod bin_color_tests {
    use super::*;

    #[test]
    fn a_host_name_is_its_own_swatch() {
        assert_eq!(bin_color_name(Some("yellow")), Some("yellow"));
        assert_eq!(bin_color_name(Some(" Gray ")), Some("grey"));
        assert_eq!(bin_swatch(Some("brown")), Some(Swatch::Brown));
    }

    /// Configurations saved before swatches stored hex: their bins keep their dots.
    #[test]
    fn a_legacy_hex_reads_as_the_tint_it_stood_for() {
        assert_eq!(bin_color_name(Some("#F4C020")), Some("yellow"));
        assert_eq!(bin_swatch(Some("#3a8a4d")), Some(Swatch::Green));
    }

    /// An arbitrary color is not a tint the booklet knows — no dot rather than a guessed one.
    #[test]
    fn anything_else_has_no_swatch() {
        assert_eq!(bin_swatch(Some("#123456")), None);
        assert_eq!(bin_swatch(Some("")), None);
        assert_eq!(bin_swatch(None), None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use portaki_test_utils::MockContext;
    use serde_json::json;

    thread_local! {
        /// How many times `problems` ran.
        pub static JUDGED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    }

    /// Judging every row again for each field of each row made a long unfinished list too costly.
    #[test]
    fn a_full_form_is_judged_once() {
        let row = json!({ "title": "x" });
        let config = json!({
            "bins": vec![row.clone(); MAX_BINS],
            "dropoff_points": vec![row; MAX_DROPOFF_POINTS]
        });
        portaki_test_utils::MockContext::host()
            .with_config(&config)
            .run(|ctx| {
                JUDGED.set(0);
                crate::host::render_host_main(ctx).expect("host form");
                assert_eq!(JUDGED.get(), 1);
            });
    }

    #[test]
    fn a_form_row_reads_with_plain_strings() {
        let config: ModuleConfig = serde_json::from_value(json!({
            "bins": [
                { "title": "Bac jaune", "items": "Emballages\nCartons", "color": "yellow" },
                { "title": "", "items": "", "color": "" }
            ],
            "collection_schedule": "Mardi matin"
        }))
        .unwrap();
        let bins = config.parse_bins();
        assert_eq!(bins.len(), 1);
        assert_eq!(bins[0].title.get("en"), "Bac jaune");
        assert_eq!(bins[0].items("en"), ["Emballages", "Cartons"]);
        assert_eq!(config.collection_schedule.get("en"), "Mardi matin");
    }

    /// Dans une ligne de liste, le formulaire hôte envoie les coordonnées en texte.
    #[test]
    fn a_dropoff_position_sent_as_text_still_reads() {
        let row: DropoffRow =
            serde_json::from_value(json!({ "title": "Verre", "lat": "43.6", "lng": "" })).unwrap();
        assert_eq!((row.lat, row.lng), (Some(43.6), None));
    }

    #[test]
    fn legacy_bins_json_becomes_bins() {
        let mapped = legacy(json!({
            "bins_json": r##"[{"id":"glass","title":{"fr":"Verre","en":"Glass"},"items":[],"color":"#3a8a4d"}]"##,
            "collection_schedule": { "fr": "Mardi", "en": "Tuesday" }
        }));
        assert_eq!(
            mapped,
            json!({
                "bins": [{ "id": "glass", "title": { "fr": "Verre", "en": "Glass" }, "items": {},
                           "color": "#3a8a4d" }],
                "collection_schedule": { "fr": "Mardi", "en": "Tuesday" }
            })
        );
        let config: ModuleConfig = serde_json::from_value(mapped).unwrap();
        assert_eq!(config.parse_bins()[0].title.get("en"), "Glass");
        assert_eq!(
            bin_swatch(config.bins[0].color.as_deref()),
            Some(Swatch::Green)
        );
        assert_eq!(config.collection_schedule.get("en"), "Tuesday");
        // A list already there wins over the old string; an unreadable string imports nothing.
        let kept = legacy(json!({ "bins": [{ "title": "Verre" }], "bins_json": "[]" }));
        assert_eq!(kept, json!({ "bins": [{ "title": "Verre" }] }));
        assert_eq!(legacy(json!({ "bins_json": "[oops" })), json!({}));
        // An empty list (the old reader's « nothing saved yet ») still takes the string.
        let empty = legacy(json!({ "bins": [], "bins_json": r#"[{"title":"Verre"}]"# }));
        assert_eq!(empty, json!({ "bins": [{ "title": "Verre" }] }));
    }

    #[test]
    fn legacy_items_become_one_text_per_language() {
        let mapped = legacy(json!({
            "bins": [{
                "id": "yellow",
                "title": { "fr": "Bac jaune", "en": "Yellow bin" },
                "items": [
                    { "fr": "Plastique", "en": "Plastic" },
                    { "fr": "", "en": " " },
                    { "fr": "Carton" }
                ],
                "color": "yellow"
            }],
            "collection_schedule": "Mardi"
        }));
        assert_eq!(
            mapped["bins"][0]["items"],
            json!({ "fr": "Plastique\nCarton", "en": "Plastic\nCarton" })
        );
        assert_eq!(mapped["collection_schedule"], "Mardi");
        let config: ModuleConfig = serde_json::from_value(mapped).unwrap();
        assert_eq!(config.bins[0].items("en-US"), ["Plastic", "Carton"]);
        assert_eq!(config.bins[0].color.as_deref(), Some("yellow"));
        assert_eq!(config.collection_schedule.get("en"), "Mardi");
    }

    #[test]
    #[serial_test::serial]
    fn the_kv_is_read_through_legacy_until_the_platform_holds_the_config() {
        let old = json!({
            "bins_json": r#"[{"id":"glass","title":{"fr":"Verre","en":"Glass"},"items":[{"fr":"Bouteilles","en":"Bottles"}]}]"#,
            "collection_schedule": { "fr": "Mardi", "en": "Tuesday" }
        });
        MockContext::guest()
            .with_kv("config", serde_json::to_vec(&old).unwrap())
            .run(|ctx| {
                let config = ModuleConfig::load(&ctx).unwrap();
                let bins = config.parse_bins();
                assert_eq!(bins[0].title.get("en"), "Glass");
                assert_eq!(bins[0].items("en"), ["Bottles"]);
                assert_eq!(config.collection_schedule.get("en"), "Tuesday");
            });
        MockContext::guest()
            .with_kv("config", serde_json::to_vec(&old).unwrap())
            .with_config(&json!({}))
            .run(|ctx| assert_eq!(ModuleConfig::load(&ctx).unwrap(), ModuleConfig::default()));
    }

    /// Sans choix enregistré : ramassage oui, local présent dès qu'une ligne en est remplie. Un
    /// choix l'emporte.
    #[test]
    fn unset_toggles_follow_what_the_host_already_had() {
        let config = |value| serde_json::from_value::<ModuleConfig>(value).unwrap();
        assert!(config(json!({})).has_collection());
        assert!(!config(json!({ "has_collection": false })).has_collection());
        assert!(!config(json!({})).has_bin_room());
        assert!(config(json!({ "bin_room_code": "1234" })).has_bin_room());
        assert!(
            !config(json!({ "bin_room_code": "1234", "bin_room_enabled": false })).has_bin_room()
        );
        assert_eq!(config(json!({})).put_out(), "evening");
        assert_eq!(config(json!({ "put_out": "before7" })).put_out(), "before7");
    }

    /// Les erreurs nomment leur champ, ligne comprise ; une ligne vide n'en a pas.
    #[test]
    fn problems_name_their_field() {
        let config: ModuleConfig = serde_json::from_value(json!({
            "bins": [{ "title": "", "items": "" }, { "title": "Bac jaune" }],
            "bin_room_enabled": true,
            "bin_room_code": "12",
            "dropoff_points": [{ "title": "Parking" }],
            "compost_enabled": true
        }))
        .unwrap();
        let fields: Vec<String> = config.problems().into_iter().map(|(f, _)| f).collect();
        assert_eq!(
            fields,
            [
                "bins.1.items",
                "bin_room_where",
                "bin_room_code",
                "dropoff_points.0.lat",
                "dropoff_points.0.accepts_household",
                "compost_location"
            ]
        );
        assert!(ModuleConfig::default().problems().is_empty());
    }

    /// Une plage d'heures se lit en ses deux bornes ; la phrase d'avant reste lue sans plage, et
    /// une plage vide ou nulle est signalée (règles communes §6).
    #[test]
    fn the_bin_room_hours_are_a_range() {
        let config = |value| serde_json::from_value::<ModuleConfig>(value).unwrap();
        let ranged = config(json!({
            "bin_room_enabled": true,
            "bin_room_where": "Cour",
            "bin_room_hours": "7 h – 21 h",
            "bin_room_hours_range": "07:00-21:00"
        }));
        assert_eq!(ranged.bin_room_hours("fr"), "07:00 – 21:00");
        assert!(ranged.checked().error_of("bin_room_hours_range").is_none());
        let legacy = config(json!({ "bin_room_hours": "7 h – 21 h" }));
        assert_eq!(legacy.bin_room_hours("fr"), "7 h – 21 h");
        let error = |range: &str| {
            config(json!({
                "bin_room_enabled": true,
                "bin_room_where": "Cour",
                "bin_room_hours_range": range
            }))
            .checked()
            .error_of("bin_room_hours_range")
            .map(|e| e.get("fr").to_string())
        };
        assert_eq!(
            error("07:00-07:00").as_deref(),
            Some("L'heure de fin doit être différente de l'heure de début.")
        );
        assert_eq!(error("7h-21h").as_deref(), Some("Heure au format 16:00."));
        assert_eq!(error("22:00-06:00"), None);
    }

    /// Sans nom, un bac rempli s'appelle « Bac {couleur} », gris sans teinte (§2.2, §9 cas 6).
    #[test]
    fn a_bin_without_a_name_is_named_after_its_colour() {
        let config: ModuleConfig = serde_json::from_value(json!({
            "bins": [
                { "items": "Emballages", "color": "yellow" },
                { "items": "Ordures" },
                { "title": "Verre", "items": "Bouteilles", "color": "green" }
            ]
        }))
        .unwrap();
        let names: Vec<String> = config
            .parse_bins()
            .iter()
            .map(|bin| bin.name_text().get("fr").to_string())
            .collect();
        assert_eq!(names, ["Bac jaune", "Bac gris", "Verre"]);
        assert_eq!(config.parse_bins()[0].name_text().get("en"), "Yellow bin");
        assert!(config.problems().is_empty());
    }

    /// 3 à 12 caractères (§2.3), jugés côté hôte où la plateforme rend le code en clair ; vide
    /// n'est pas une erreur.
    #[test]
    fn the_bin_room_code_is_three_to_twelve_characters() {
        let error = |code: &str| {
            serde_json::from_value::<ModuleConfig>(json!({
                "bin_room_enabled": true,
                "bin_room_where": "Cour",
                "bin_room_code": code
            }))
            .unwrap()
            .checked()
            .error_of("bin_room_code")
            .is_some()
        };
        assert!(error("12"));
        assert!(error("1234567890123"));
        assert!(!error("123"));
        assert!(!error("123456789012"));
        assert!(!error(""));
    }

    /// Les jours d'un bac comptent pour la prochaine collecte ; un bac sans jour avertit, sauf si
    /// le logement en a ou n'a pas de ramassage.
    #[test]
    fn bin_days_feed_the_collection() {
        let config: ModuleConfig = serde_json::from_value(json!({
            "bins": [
                { "title": "Jaune", "items": "Emballages", "days": ["fri", "tue"] },
                { "title": "Vert", "items": "Verre", "days": "mon" },
                { "title": "Gris", "items": "Ordures" }
            ]
        }))
        .unwrap();
        assert_eq!(config.collection_days(), ["mon", "tue", "fri"]);
        assert_eq!(config.bins[1].days, ["mon"]);
        assert_eq!(
            config
                .bin_without_days()
                .map(|bin| bin.title.get("fr").to_string()),
            Some("Gris".to_string())
        );
        let rural = ModuleConfig {
            has_collection: Some(false),
            ..config.clone()
        };
        assert!(rural.bin_without_days().is_none());
        let global = ModuleConfig {
            collects_wed: true,
            ..config
        };
        assert!(global.bin_without_days().is_none());
    }
}
