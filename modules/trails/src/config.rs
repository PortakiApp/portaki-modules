//! Host configuration, held by the platform (`#[portaki_sdk::config]`).

use portaki_sdk::config::check;
use portaki_sdk::contracts::i18n::I18nText;
use serde::{Deserialize, Serialize};

use crate::texts::cached_text;

/// Combien d'itinéraires la configuration accepte (spec Randonnées §2.1).
///
/// ponytail: au-delà de huit, la spec veut un filtre par niveau en tête de la carte du voyageur ;
/// la liste reste groupée par niveau en attendant.
pub const MAX_TRAILS: usize = 30;

/// Les bornes des mesures (§2.1).
pub const DURATION_MIN: (f64, f64) = (5.0, 1_440.0);
pub const DISTANCE_KM: (f64, f64) = (0.1, 100.0);
pub const ELEVATION_M: (f64, f64) = (0.0, 5_000.0);

/// « Avant de partir » : cinq conseils au plus, de 120 caractères chacun (§2.1).
pub const MAX_TIPS: usize = 5;
pub const TIP_CHARS: usize = 120;

/// Les trois niveaux, figés et traduits (§2.23). Pas de texte libre : « assez sportif » ne se
/// compare à rien, et un niveau sert à choisir entre deux randonnées.
///
/// La forme (▲, ▲▲, ▲▲▲) vit dans les traductions, avec le libellé : c'est ce qui rend la
/// difficulté lisible sans couleur. Et la difficulté n'est pas un statut — donc jamais de vert,
/// d'orange ni de rouge.
pub const LEVELS: &[&str] = &["easy", "moderate", "hard"];

/// Boucle, aller-retour ou aller simple (un retour à prévoir).
pub const SHAPES: &[&str] = &["loop", "round_trip", "one_way"];

/// Au-delà, le départ n'est plus « devant le logement » : la fiche propose un itinéraire.
pub const FAR_START_METRES: f64 = 1_000.0;

/// En dessous, le départ est le logement : pas de second repère sur le plan, et pas d'itinéraire.
pub const AT_PROPERTY_METRES: f64 = 120.0;

/// Sur la page publique, en dessous de cette distance au logement, le départ est « le logement ».
///
/// Plus large que [`AT_PROPERTY_METRES`] : là, il s'agit de ne pas doubler une épingle sur le plan
/// du voyageur ; ici, de ne rien laisser deviner de l'adresse à un visiteur sans séjour. Calculé
/// côté hôte, depuis la position réelle — la page publique n'a que le centre flouté.
pub const PUBLIC_AT_PROPERTY_METRES: f64 = 300.0;

/// Au-delà, le départ n'est plus « autour du logement » : une faute de pose sur le plan (§2.1).
pub const MAX_START_METRES: f64 = 100_000.0;

/// Combien d'itinéraires la page publique montre : en dessous, le bloc ne sort pas ; au-delà, les
/// premiers dans l'ordre du formulaire.
pub const PUBLIC_MIN: usize = 2;
pub const PUBLIC_MAX: usize = 4;

/// The keys are the names of the host form fields: the platform takes `updateConfig` itself.
// Pas d'`Eq` : un départ porte des coordonnées, et deux flottants ne se comparent pas par égalité
// totale.
#[portaki_sdk::config]
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct ModuleConfig {
    /// Les itinéraires. La porte de publication vit dans `publishReadiness`, qui sait compter les
    /// lignes complètes — ce qu'un `required` sur une liste ne fait pas.
    ///
    /// `local` : copiés vers un autre logement avec leurs traces, mais marqués « À vérifier » —
    /// les départs et leurs distances sont à revoir là-bas.
    #[field(local, label = "config.trails")]
    pub trails: Vec<TrailRow>,
    /// Le lien « tous les sentiers de la commune », en bas de la liste.
    #[field(label = "host.commune.label")]
    pub commune_url: String,
    /// Le bloc « Randonnées » de la page publique du logement. Éteint par défaut.
    #[field(label = "host.public.enabled")]
    pub public_enabled: bool,
    /// Les itinéraires de la page publique, 2 à 4, par identifiant de route, dans l'ordre choisi.
    ///
    /// À plat et en `structured` : le choix multiple envoie un vrai tableau, qu'un champ `text`
    /// ferait refuser par la plateforme.
    #[field(
        kind = "structured",
        label = "host.public.trails",
        visible_when = "public_enabled=true"
    )]
    #[serde(deserialize_with = "id_list")]
    pub public_trails: Vec<String>,
}

impl ModuleConfig {
    /// Ce qui ne va pas, champ par champ (`trails.<i>.title`…) — sous le champ dans le
    /// formulaire, et dans `publishReadiness`. `property` est la position réelle du logement :
    /// sans elle, le départ n'est pas jugé trop loin.
    pub fn problems(&self, property: Option<(f64, f64)>) -> Vec<(String, I18nText)> {
        let mut problems: Vec<(String, I18nText)> = Vec::new();
        if let Some(error) = check::https_url(self.commune_url.trim()) {
            problems.push(("commune_url".into(), error));
        }
        let filled = self.trails.iter().filter(|t| !t.is_blank()).count();
        if filled > MAX_TRAILS {
            problems.push(("trails".into(), cached_text!("host.trails.tooMany")));
        }
        let out_of = |value: Option<f64>, (min, max): (f64, f64)| {
            value.is_some_and(|v| !(min..=max).contains(&v))
        };
        for (index, trail) in self.trails.iter().enumerate() {
            if trail.is_blank() {
                continue;
            }
            let title = if trail.title.is_blank() {
                Some(cached_text!("host.trails.title.required"))
            } else {
                trail
                    .title
                    .by_language()
                    .find_map(|(_, title)| check::max_chars(title, 60))
            };
            // À plus de 100 km, le départ a été posé ailleurs que là où l'hôte le croit. Un départ
            // absent n'est pas ici : il avertit sans bloquer ([`TrailRow::start_missing`]).
            let start_misplaced = trail.coordinates().is_some_and(|start| {
                property.is_some_and(|property| {
                    crate::format::haversine_metres(property, start) > MAX_START_METRES
                })
            });
            let (season_from, season_to) = (trail.season_from.trim(), trail.season_to.trim());
            let season = |own: &str, other: &str| {
                if own.is_empty() && !other.is_empty() {
                    Some(cached_text!("host.trails.season.both"))
                } else if !own.is_empty() && parse_month_day(own).is_none() {
                    Some(cached_text!("host.trails.season.format"))
                } else {
                    None
                }
            };
            for (key, error) in [
                ("title", title),
                (
                    "level",
                    trail
                        .level_key()
                        .is_none()
                        .then(|| cached_text!("host.trails.level.required")),
                ),
                (
                    "duration_min",
                    out_of(trail.duration_total(), DURATION_MIN)
                        .then(|| cached_text!("host.trails.duration.range")),
                ),
                (
                    "distance_km",
                    out_of(trail.distance_km, DISTANCE_KM)
                        .then(|| cached_text!("host.trails.distance.range")),
                ),
                (
                    "elevation_m",
                    out_of(trail.elevation_m, ELEVATION_M)
                        .then(|| cached_text!("host.trails.elevation.range")),
                ),
                ("link_url", check::https_url(trail.link_url.trim())),
                (
                    "description",
                    trail
                        .description
                        .by_language()
                        .find_map(|(_, text)| check::max_chars(text, 1_200)),
                ),
                (
                    "lat",
                    start_misplaced.then(|| cached_text!("host.trails.start.required")),
                ),
                ("tips", trail.tips_problem()),
                ("season_from", season(season_from, season_to)),
                ("season_to", season(season_to, season_from)),
            ] {
                if let Some(error) = error {
                    problems.push((format!("trails.{index}.{key}"), error));
                }
            }
        }
        problems
    }

    /// Le message à afficher sous `field`, s'il y en a un.
    pub fn error_of(&self, field: &str, property: Option<(f64, f64)>) -> Option<I18nText> {
        self.problems(property)
            .into_iter()
            .find(|(name, _)| name == field)
            .map(|(_, error)| error)
    }

    /// Les itinéraires que le voyageur voit, dans l'ordre du formulaire.
    pub fn parse_trails(&self) -> Vec<TrailRow> {
        self.trails
            .iter()
            .filter(|row| row.is_complete())
            .take(MAX_TRAILS)
            .cloned()
            .collect()
    }

    /// Les lignes commencées mais sans niveau ni titre : l'hôte croit les avoir écrites.
    pub fn trails_incomplete(&self) -> usize {
        self.trails
            .iter()
            .filter(|row| !row.is_blank() && !row.is_complete())
            .count()
    }

    /// Les itinéraires complets auxquels il manque une mesure — ils s'affichent, avec moins de
    /// tuiles.
    pub fn trails_missing_stats(&self) -> usize {
        self.parse_trails()
            .iter()
            .filter(|row| row.duration().is_none() || row.distance().is_none())
            .count()
    }

    /// Le lien de la commune, quand c'en est un.
    pub fn commune_link(&self) -> Option<&str> {
        let url = self.commune_url.trim();
        url.starts_with("https://").then_some(url)
    }

    pub fn is_empty(&self) -> bool {
        self.parse_trails().is_empty()
    }

    /// Les itinéraires affichables, avec leur identifiant de route — ce que le choix propose.
    pub fn routed_trails(&self) -> Vec<(String, TrailRow)> {
        self.trails
            .iter()
            .enumerate()
            .filter(|(_, row)| row.is_complete())
            .take(MAX_TRAILS)
            .map(|(index, row)| (row.route_id(index), row.clone()))
            .collect()
    }

    /// Les itinéraires choisis pour la page publique qui s'affichent encore, dans l'ordre du choix.
    pub fn public_chosen(&self) -> Vec<TrailRow> {
        let routed = self.routed_trails();
        let mut out: Vec<TrailRow> = Vec::new();
        let mut seen: Vec<&str> = Vec::new();
        for id in &self.public_trails {
            if seen.contains(&id.as_str()) {
                continue;
            }
            seen.push(id);
            if let Some((_, row)) = routed.iter().find(|(route, _)| route == id) {
                out.push(row.clone());
            }
        }
        out
    }

    /// Ce que la page publique montre : rien quand le bloc est éteint ou qu'il manque des
    /// itinéraires, sinon les [`PUBLIC_MAX`] premiers cochés.
    pub fn public_trails(&self) -> Vec<TrailRow> {
        if !self.public_enabled {
            return Vec::new();
        }
        let chosen = self.public_chosen();
        if chosen.len() < PUBLIC_MIN {
            return Vec::new();
        }
        chosen.into_iter().take(PUBLIC_MAX).collect()
    }
}

/// Un itinéraire.
#[portaki_sdk::params]
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct TrailRow {
    #[serde(skip_serializing_if = "String::is_empty")]
    pub id: String,
    pub title: I18nText,
    /// Une des valeurs de [`LEVELS`]. Rien d'autre ne s'affiche.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub level: String,
    /// Une des valeurs de [`SHAPES`] ; absente, la tuile « Type » disparaît.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub shape: String,
    /// Les trois mesures sont des flottants, y compris la durée et le dénivelé.
    ///
    /// Le `NumberInput` du formulaire hôte envoie un nombre, pas un entier : un hôte qui tape
    /// « 7,5 » en minutes, ou la plateforme qui renvoie `60.0` après un enregistrement, suffisait
    /// à faire refuser toute la configuration par serde — et le module rendait son état d'erreur
    /// à partir du premier enregistrement. Les accesseurs arrondissent à l'affichage.
    #[serde(
        deserialize_with = "lenient_number",
        skip_serializing_if = "Option::is_none"
    )]
    pub duration_min: Option<f64>,
    /// La durée telle que le formulaire la saisit, en heures et minutes (§2.1). Présentes, elles
    /// l'emportent sur `duration_min`, la clé d'avant, qui reste lue pour les lignes anciennes.
    #[serde(
        deserialize_with = "lenient_number",
        skip_serializing_if = "Option::is_none"
    )]
    pub duration_h: Option<f64>,
    #[serde(
        deserialize_with = "lenient_number",
        skip_serializing_if = "Option::is_none"
    )]
    pub duration_m: Option<f64>,
    #[serde(
        deserialize_with = "lenient_number",
        skip_serializing_if = "Option::is_none"
    )]
    pub distance_km: Option<f64>,
    #[serde(
        deserialize_with = "lenient_number",
        skip_serializing_if = "Option::is_none"
    )]
    pub elevation_m: Option<f64>,
    pub description: I18nText,
    /// « Avant de partir » : un conseil par ligne. Vide, le livret montre l'eau et la météo.
    pub tips: I18nText,
    /// Le départ, tel que le sélecteur l'a résolu.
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
    /// La fiche de l'itinéraire chez un tiers (Visorando, IGN) — le bouton « Ouvrir la trace ».
    #[serde(skip_serializing_if = "String::is_empty")]
    pub link_url: String,
    /// La trace déposée par l'hôte : `portaki-file:<id>`, jamais les octets.
    ///
    /// C'est elle qui donne le tracé sur le plan, et c'est elle que le voyageur télécharge pour
    /// son application de randonnée — donc le fichier d'origine, pas une version recalculée.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub gpx_file: String,
    /// La photo du sentier, en référence `portaki-file:` — ce qu'on voit avant de partir.
    #[serde(default)]
    pub photo: String,
    /// Le départ est au logement (moins de [`PUBLIC_AT_PROPERTY_METRES`] de sa position réelle).
    ///
    /// Proposé par le formulaire hôte, qui seul connaît la position réelle, et enregistré avec la
    /// ligne. Absent tant que l'hôte n'a pas enregistré : la page publique ne dit alors rien du
    /// départ — elle n'en montre de toute façon jamais l'adresse ni la position.
    #[serde(
        deserialize_with = "lenient_opt_bool",
        skip_serializing_if = "Option::is_none"
    )]
    pub starts_at_property: Option<bool>,
    /// La saison, sans année : `JJ/MM` comme le formulaire la saisit, ou `MM-JJ` comme avant —
    /// « 01/04 » ou « 04-01 » pour le 1er avril. Vides : toute l'année.
    /// Hors saison, l'itinéraire reste listé, avec un badge « Hors saison ».
    #[serde(skip_serializing_if = "String::is_empty")]
    pub season_from: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub season_to: String,
}

/// `JJ/MM` (le formulaire) ou `MM-JJ` (les saisons d'avant) en un nombre comparable (`0415` pour
/// le 15 avril), ou `None` quand ce n'est pas une date du calendrier. Copié de `facility-hours`
/// (`schedule::parse_month_day`).
pub fn parse_month_day(raw: &str) -> Option<u32> {
    let raw = raw.trim();
    let (month, day) = match raw.split_once('/') {
        Some((day, month)) => (month, day),
        None => raw.split_once('-')?,
    };
    let month: u32 = month.trim().parse().ok()?;
    let day: u32 = day.trim().parse().ok()?;
    // 31 partout : refuser le 31 janvier parce qu'un mois voisin est plus court serait pire.
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    Some(month * 100 + day)
}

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

/// `true`, `"true"`, ou rien : un interrupteur de formulaire envoie l'un ou l'autre, et un texte
/// inattendu ne doit pas faire refuser toute la configuration.
fn lenient_opt_bool<'de, D>(deserializer: D) -> Result<Option<bool>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Ok(match serde_json::Value::deserialize(deserializer)? {
        serde_json::Value::Bool(value) => Some(value),
        serde_json::Value::String(value) => match value.trim() {
            "true" => Some(true),
            "false" => Some(false),
            _ => None,
        },
        _ => None,
    })
}

/// Une liste d'identifiants, en tableau ou en texte : le choix multiple envoie un tableau ; les
/// brouillons d'avant le gardaient en JSON dans une chaîne (`"[\"a\",\"b\"]"`), ou en virgules.
fn id_list<'de, D>(deserializer: D) -> Result<Vec<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    use serde_json::Value;
    Ok(match Value::deserialize(deserializer)? {
        Value::Array(items) => items
            .into_iter()
            .filter_map(|item| item.as_str().map(|id| id.trim().to_string()))
            .filter(|id| !id.is_empty())
            .collect(),
        Value::String(text) => serde_json::from_str::<Vec<String>>(&text).unwrap_or_else(|_| {
            text.split(',')
                .map(|id| id.trim().to_string())
                .filter(|id| !id.is_empty())
                .collect()
        }),
        _ => Vec::new(),
    })
}

/// Une mesure utilisable : finie et strictement positive.
fn positive(value: Option<f64>) -> Option<f64> {
    value.filter(|measure| measure.is_finite() && *measure > 0.0)
}

impl TrailRow {
    /// La référence de la trace, si elle en est bien une — une URL externe n'en est pas une.
    pub fn gpx_ref(&self) -> Option<portaki_sdk::files::FileRef> {
        portaki_sdk::files::FileRef::parse(&self.gpx_file)
    }

    /// La photo déposée, en référence, ou `None` quand il n'y en a pas.
    pub fn photo_ref(&self) -> Option<&str> {
        let photo = self.photo.trim();
        (!photo.is_empty()).then_some(photo)
    }

    /// Rien que le formulaire montre : une ligne que l'hôte a laissée (ou vidée).
    pub fn is_blank(&self) -> bool {
        self.title.is_blank()
            && self.description.is_blank()
            && self.level.trim().is_empty()
            && self.coordinates().is_none()
    }

    /// De quoi s'afficher : un titre et un niveau connu.
    ///
    /// Le niveau n'a pas de défaut, et c'est voulu : annoncer « Facile » un sentier que l'hôte n'a
    /// pas qualifié envoie un voyageur en tongs sur six cents mètres de dénivelé. Sans niveau, la
    /// ligne reste dans la configuration et ne s'affiche pas.
    pub fn is_complete(&self) -> bool {
        !self.title.is_blank() && self.level_key().is_some()
    }

    /// Le niveau, s'il est l'une des trois valeurs.
    pub fn level_key(&self) -> Option<&str> {
        let level = self.level.trim();
        LEVELS.iter().copied().find(|known| *known == level)
    }

    /// La forme, si elle est l'une de [`SHAPES`].
    ///
    /// `out_and_back` est ce qu'écrivait le pré-remplissage GPX avant 0.7.1 : c'est un aller-retour,
    /// et le lire comme tel garde la tuile « Type » des itinéraires déjà enregistrés.
    pub fn shape_key(&self) -> Option<&'static str> {
        let shape = match self.shape.trim() {
            "out_and_back" => "round_trip",
            other => other,
        };
        SHAPES.iter().copied().find(|known| *known == shape)
    }

    pub fn coordinates(&self) -> Option<(f64, f64)> {
        Some((self.lat?, self.lng?))
    }

    /// La durée saisie, en minutes : heures et minutes quand le formulaire les a envoyées, sinon
    /// `duration_min`.
    ///
    /// ponytail: vider les deux cases ne vide pas `duration_min` d'une ligne ancienne, qui revient
    /// alors — rien ne distingue « vidé » de « jamais saisi » sans une clé de plus.
    pub fn duration_total(&self) -> Option<f64> {
        match (self.duration_h, self.duration_m) {
            (None, None) => self.duration_min,
            (hours, minutes) => Some(hours.unwrap_or(0.0) * 60.0 + minutes.unwrap_or(0.0)),
        }
    }

    /// La durée de marche, en minutes entières. Une durée nulle ou négative n'est pas une mesure.
    pub fn duration(&self) -> Option<u32> {
        positive(self.duration_total()).map(|minutes| minutes.round() as u32)
    }

    /// Les conseils « Avant de partir » dans `locale`, une ligne chacun, vides retirées.
    pub fn tip_lines(&self, locale: &str) -> Vec<String> {
        self.tips
            .get(locale)
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::to_string)
            .collect()
    }

    /// Plus de [`MAX_TIPS`] conseils, ou un conseil de plus de [`TIP_CHARS`] caractères.
    fn tips_problem(&self) -> Option<I18nText> {
        self.tips.by_language().find_map(|(_, text)| {
            let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
            if lines.len() > MAX_TIPS {
                Some(cached_text!("host.trails.tips.tooMany"))
            } else {
                lines
                    .iter()
                    .find_map(|line| check::max_chars(line, TIP_CHARS))
            }
        })
    }

    /// La distance, au dixième de kilomètre près à l'affichage.
    pub fn distance(&self) -> Option<f64> {
        positive(self.distance_km)
    }

    /// Le dénivelé positif, en mètres entiers. Zéro est une mesure — un sentier plat — donc il
    /// s'affiche ; un négatif n'en est pas une.
    pub fn elevation(&self) -> Option<u32> {
        let metres = self.elevation_m?;
        (metres.is_finite() && metres >= 0.0).then(|| metres.round() as u32)
    }

    /// L'identifiant de route de la fiche, stable par ligne.
    pub fn route_id(&self, index: usize) -> String {
        let id = self.id.trim();
        if id.is_empty() {
            format!("t{index}")
        } else {
            id.to_string()
        }
    }

    /// Le départ est-il au logement, vu de la position réelle `property` ?
    ///
    /// Ce que le formulaire hôte propose quand l'hôte n'a pas encore enregistré de réponse.
    pub fn near_property(&self, property: Option<(f64, f64)>) -> bool {
        match (property, self.coordinates()) {
            (Some(property), Some(start)) => {
                crate::format::haversine_metres(property, start) < PUBLIC_AT_PROPERTY_METRES
            }
            _ => false,
        }
    }

    /// Une ligne écrite sans départ sur le plan : ni repère, ni « itinéraire jusqu'au départ ».
    ///
    /// Un avertissement, pas un blocage : des itinéraires existants n'ont pas de position et
    /// s'affichent quand même.
    pub fn start_missing(&self) -> bool {
        !self.is_blank() && self.coordinates().is_none()
    }

    /// `today` (`MMJJ`, voir [`parse_month_day`]) tombe-t-il dans la saison ? Toujours vrai sans
    /// saison complète et lisible : un badge « Hors saison » deviné détourne d'un sentier ouvert.
    pub fn in_season(&self, today: u32) -> bool {
        let Some((from, to)) =
            parse_month_day(&self.season_from).zip(parse_month_day(&self.season_to))
        else {
            return true;
        };
        if from <= to {
            (from..=to).contains(&today)
        } else {
            // La saison passe l'hiver : de `from` à la fin de l'année, puis jusqu'à `to`.
            today >= from || today <= to
        }
    }

    /// Le lien tiers, quand c'en est un.
    pub fn link(&self) -> Option<&str> {
        let url = self.link_url.trim();
        url.starts_with("https://").then_some(url)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn parsed(value: serde_json::Value) -> ModuleConfig {
        serde_json::from_value(value).expect("config")
    }

    #[test]
    fn a_trail_without_a_level_does_not_reach_the_guest() {
        let config = parsed(json!({
            "trails": [
                { "title": "Phare de la Garoupe", "level": "easy" },
                { "title": "Baou de Saint-Jeannet" },
                { "title": "Vallée de la Brague", "level": "très dur" },
                {}
            ]
        }));
        let shown = config.parse_trails();
        assert_eq!(shown.len(), 1);
        assert_eq!(shown[0].title.get("fr"), "Phare de la Garoupe");
        // Deux lignes commencées sans niveau connu, pas la quatrième qui est vide.
        assert_eq!(config.trails_incomplete(), 2);
    }

    #[test]
    fn only_https_links_are_offered() {
        let refused = parsed(json!({
            "trails": [{ "title": "A", "level": "hard", "link_url": "javascript:alert(1)" }],
            "commune_url": "www.antibesjuanlespins.com"
        }));
        assert_eq!(refused.trails[0].link(), None);
        assert_eq!(refused.commune_link(), None);

        let accepted = parsed(json!({
            "trails": [{ "title": "A", "level": "hard", "link_url": " https://visorando.com/x " }],
            "commune_url": "https://www.antibesjuanlespins.com"
        }));
        assert_eq!(accepted.trails[0].link(), Some("https://visorando.com/x"));
        assert!(accepted.commune_link().is_some());
    }

    #[test]
    fn the_form_sends_more_rows_than_the_bound_allows() {
        let rows: Vec<_> = (0..MAX_TRAILS + 3)
            .map(|i| json!({ "title": format!("Sentier {i}"), "level": "easy" }))
            .collect();
        let config = parsed(json!({ "trails": rows }));
        assert_eq!(config.parse_trails().len(), MAX_TRAILS);
    }

    #[test]
    fn a_route_id_falls_back_to_the_row_index() {
        let row = TrailRow::default();
        assert_eq!(row.route_id(4), "t4");
        let named = TrailRow {
            id: "garoupe".into(),
            ..TrailRow::default()
        };
        assert_eq!(named.route_id(4), "garoupe");
    }

    /// Le formulaire hôte envoie des nombres, pas des entiers : `60.0` doit se relire.
    ///
    /// Avec un `u32`, serde refusait la ligne — donc toute la configuration — et le module rendait
    /// son état d'erreur dès le premier enregistrement d'un hôte.
    #[test]
    fn a_measure_sent_as_a_float_still_reads() {
        let config = parsed(json!({
            "trails": [{ "title": "A", "level": "easy",
                         "duration_min": 60.0, "distance_km": 2.6, "elevation_m": 80.0 }]
        }));
        let row = &config.trails[0];
        assert_eq!(row.duration(), Some(60));
        assert_eq!(row.elevation(), Some(80));
        assert_eq!(row.distance(), Some(2.6));
        // Une durée saisie à la virgule s'arrondit à la minute.
        let rounded = parsed(json!({
            "trails": [{ "title": "A", "level": "easy", "duration_min": 7.5, "elevation_m": 12.4 }]
        }));
        assert_eq!(rounded.trails[0].duration(), Some(8));
        assert_eq!(rounded.trails[0].elevation(), Some(12));
    }

    /// Dans une ligne de liste, le formulaire hôte envoie ses nombres en texte : le premier
    /// enregistrement rendait le module illisible, pour l'hôte comme pour le voyageur.
    #[test]
    fn numbers_sent_as_text_still_read() {
        let config = parsed(json!({
            "trails": [{ "title": "A", "level": "easy", "duration_h": "3", "duration_m": "0",
                         "distance_km": "2,6", "elevation_m": "258",
                         "lat": "43.60031", "lng": "" }]
        }));
        let row = &config.trails[0];
        assert_eq!(row.duration(), Some(180));
        assert_eq!(row.distance(), Some(2.6));
        assert_eq!(row.elevation(), Some(258));
        assert_eq!((row.lat, row.lng), (Some(43.60031), None));
    }

    /// Ce qui n'est pas une mesure ne s'affiche pas : zéro minute, une distance négative, un NaN.
    #[test]
    fn an_absurd_measure_is_not_a_measure() {
        let config = parsed(json!({
            "trails": [{ "title": "A", "level": "easy",
                         "duration_min": 0, "distance_km": -3, "elevation_m": -10 }]
        }));
        let row = &config.trails[0];
        assert_eq!(row.duration(), None);
        assert_eq!(row.distance(), None);
        assert_eq!(row.elevation(), None);
        // Un sentier plat garde son dénivelé : zéro mètre est une mesure.
        let flat = parsed(json!({
            "trails": [{ "title": "A", "level": "easy", "elevation_m": 0 }]
        }));
        assert_eq!(flat.trails[0].elevation(), Some(0));
    }

    #[test]
    fn a_shape_the_host_did_not_choose_has_no_tile() {
        let row = TrailRow {
            shape: "ligne droite".into(),
            ..TrailRow::default()
        };
        assert_eq!(row.shape_key(), None);
        let loop_row = TrailRow {
            shape: " loop ".into(),
            ..TrailRow::default()
        };
        assert_eq!(loop_row.shape_key(), Some("loop"));
    }

    /// Le pré-remplissage GPX écrivait `out_and_back` : ces itinéraires gardent leur tuile.
    #[test]
    fn a_stored_out_and_back_reads_as_a_round_trip() {
        let row = TrailRow {
            shape: "out_and_back".into(),
            ..TrailRow::default()
        };
        assert_eq!(row.shape_key(), Some("round_trip"));
    }

    /// Les bornes de la spec, sur la ligne et le champ qui les dépassent ; une ligne vide n'a rien.
    #[test]
    fn problems_name_their_field() {
        let config: ModuleConfig = serde_json::from_value(serde_json::json!({
            "commune_url": "visorando.com",
            "trails": [
                { "title": "" },
                { "title": "Garoupe", "level": "easy", "duration_min": 2, "distance_km": 150,
                  "elevation_m": 120, "link_url": "https://www.visorando.com/x" }
            ]
        }))
        .unwrap();
        let fields: Vec<String> = config.problems(None).into_iter().map(|(f, _)| f).collect();
        assert_eq!(
            fields,
            [
                "commune_url",
                "trails.1.duration_min",
                "trails.1.distance_km"
            ]
        );
    }

    fn start_problem(trail: serde_json::Value, property: Option<(f64, f64)>) -> Option<String> {
        parsed(json!({ "trails": [trail] }))
            .error_of("trails.0.lat", property)
            .map(|error| error.get("fr").to_string())
    }

    /// Un départ posé l'est à 100 km au plus du logement (§2.1) ; un départ absent ne bloque pas.
    #[test]
    fn a_start_is_near_the_property() {
        let home = Some((43.56, 7.13));
        let row =
            |lat: f64, lng: f64| json!({ "title": "A", "level": "easy", "lat": lat, "lng": lng });
        let unplaced = json!({ "title": "A", "level": "easy" });
        assert_eq!(start_problem(unplaced.clone(), home), None);
        assert!(parsed(json!({ "trails": [unplaced] })).trails[0].start_missing());
        // Grasse, une trentaine de kilomètres : un départ du coin.
        assert_eq!(start_problem(row(43.66, 6.92), home), None);
        // Paris : posé au mauvais endroit.
        assert!(start_problem(row(48.85, 2.35), home).is_some());
        // Sans position du logement, on ne juge pas la distance.
        assert_eq!(start_problem(row(48.85, 2.35), None), None);
    }

    /// Les deux dates ou aucune, au format `MM-JJ`.
    #[test]
    fn a_season_needs_both_dates_in_month_day() {
        let problems = |from: &str, to: &str| -> Vec<String> {
            parsed(
                json!({ "trails": [{ "title": "A", "level": "easy", "lat": 43.56, "lng": 7.13,
                                        "season_from": from, "season_to": to }] }),
            )
            .problems(None)
            .into_iter()
            .map(|(field, _)| field)
            .collect()
        };
        assert!(problems("", "").is_empty());
        assert!(problems("04-01", "10-31").is_empty());
        assert_eq!(problems("04-01", ""), ["trails.0.season_to"]);
        assert_eq!(problems("1er avril", "10-31"), ["trails.0.season_from"]);
    }

    /// Hors saison entre deux dates, y compris une saison qui passe l'hiver.
    #[test]
    fn a_season_closes_outside_its_dates() {
        let row = |from: &str, to: &str| TrailRow {
            season_from: from.into(),
            season_to: to.into(),
            ..TrailRow::default()
        };
        let summer = row("04-01", "10-31");
        assert!(summer.in_season(415));
        assert!(!summer.in_season(115));
        let winter = row("12-01", "03-31");
        assert!(winter.in_season(115));
        assert!(!winter.in_season(715));
        // Sans saison, ou une saison illisible : toute l'année.
        assert!(row("", "").in_season(115));
        assert!(row("avril", "10-31").in_season(115));
        // Le formulaire saisit `JJ/MM` : la même saison d'été.
        let typed = row("01/04", "31/10");
        assert!(typed.in_season(415));
        assert!(!typed.in_season(115));
        assert_eq!(parse_month_day("31/10"), parse_month_day("10-31"));
        assert_eq!(parse_month_day("10/31"), None);
    }

    /// Heures et minutes l'emportent ; sans elles, la durée d'avant reste lue.
    #[test]
    fn a_duration_composes_hours_and_minutes() {
        let config = parsed(json!({
            "trails": [
                { "title": "A", "level": "easy", "duration_min": 90, "duration_h": 1, "duration_m": 45 },
                { "title": "B", "level": "easy", "duration_min": 90 },
                { "title": "C", "level": "easy", "duration_m": 40 },
                { "title": "D", "level": "easy", "duration_h": 30 }
            ]
        }));
        let durations: Vec<_> = config.trails.iter().map(TrailRow::duration).collect();
        assert_eq!(durations, [Some(105), Some(90), Some(40), Some(1_800)]);
        assert!(config.error_of("trails.3.duration_min", None).is_some());
        assert!(config.error_of("trails.0.duration_min", None).is_none());
    }

    /// Cinq conseils au plus, de 120 caractères chacun ; les lignes vides ne comptent pas.
    #[test]
    fn tips_are_five_short_lines() {
        let problem = |tips: &str| {
            parsed(json!({ "trails": [{ "title": "A", "level": "easy", "tips": tips }] }))
                .error_of("trails.0.tips", None)
                .is_some()
        };
        assert!(!problem("Prenez de l'eau\n\nVérifiez la météo"));
        assert!(problem("a\nb\nc\nd\ne\nf"));
        assert!(problem(&"x".repeat(121)));
        let row = &parsed(json!({ "trails": [{ "tips": " eau \n\n météo " }] })).trails[0];
        assert_eq!(row.tip_lines("fr"), ["eau", "météo"]);
    }
}
