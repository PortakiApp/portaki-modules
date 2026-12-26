//! Lire une trace GPS déposée par l'hôte : les points, et ce qu'on en déduit.
//!
//! Le fichier est servi tel quel au voyageur qui le télécharge, donc on ne le réécrit jamais ; on
//! en tire des points, une distance, un dénivelé et une forme, qui pré-remplissent les champs que
//! l'hôte reste libre de corriger (§2.23).
//!
//! Le parseur ne construit pas d'arbre XML : il balaie le texte à la recherche des `<trkpt>` et de
//! leurs `<ele>`. C'est assez pour un GPX, et ça ne peut pas se faire piéger par ce qu'un parseur
//! complet accepterait — entités, inclusions, imbrications profondes. La plateforme refuse déjà
//! toute déclaration de document au dépôt ; ceci est la seconde ceinture.

use portaki_sdk::sdui::GeoPoint;

/// Au-delà, on simplifie plus fort : une trace tient dans une carte, pas dans une base.
pub const MAX_POINTS: usize = 400;

/// Rayon terrestre moyen, en mètres.
const EARTH_RADIUS_M: f64 = 6_371_000.0;

/// Une trace lue, et ce qu'elle dit d'elle-même.
#[derive(Debug, Clone, PartialEq)]
pub struct Track {
    /// Les points, dans l'ordre, déjà simplifiés.
    pub points: Vec<GeoPoint>,
    /// Longueur cumulée, en kilomètres.
    pub distance_km: f64,
    /// Somme des montées seules, en mètres — le dénivelé positif, pas l'amplitude.
    pub elevation_m: f64,
    /// `loop` quand l'arrivée rejoint le départ, sinon `round_trip` — une valeur de [`crate::SHAPES`].
    /// Une trace qui s'arrête loin du départ est le plus souvent l'aller d'un aller-retour ; un
    /// aller simple ne s'en distingue pas, l'hôte le choisit lui-même.
    pub shape: &'static str,
    /// Au moins un point porte son altitude. Sans elle, `elevation_m` vaut zéro sans rien
    /// mesurer : le dénivelé reste à saisir (§3).
    pub has_elevation: bool,
    /// Le nom que la trace se donne (`<name>`), proposé comme titre (§4).
    pub name: Option<String>,
}

impl Track {
    /// La durée de marche estimée, en minutes : 4 km/h, plus une heure par 600 m de montée (§4).
    pub fn duration_min(&self) -> f64 {
        (self.distance_km / 4.0 + self.elevation_m / 600.0) * 60.0
    }
}

/// Une boucle se referme : moins de cette distance entre le départ et l'arrivée.
const LOOP_TOLERANCE_M: f64 = 120.0;

/// Les points d'un GPX, dans l'ordre du fichier.
///
/// Les attributs sont lus sur le `<trkpt>` lui-même ; une altitude vaut pour le point qui la
/// précède. Un point dont la latitude ou la longitude ne se lit pas est sauté plutôt que de
/// décaler toute la suite.
///
/// Un itérateur : [`refusal`] s'arrête au deuxième point. Chaque recherche repart d'où la
/// précédente s'est arrêtée, le texte n'est parcouru qu'une fois.
fn read_points(xml: &str) -> impl Iterator<Item = (GeoPoint, Option<f64>)> + '_ {
    // Les points d'une trace, puis, passé le dernier, ceux d'un itinéraire.
    let mut tag = "trkpt";
    let mut next_point = move |rest: &str| {
        find_tag(rest, tag).or_else(|| {
            tag = "rtept";
            find_tag(rest, tag)
        })
    };
    let mut rest = xml;
    let mut next = next_point(rest);
    std::iter::from_fn(move || loop {
        rest = &rest[next?..];
        let end = rest.find('>')?;
        let open = &rest[..end];
        rest = &rest[end + 1..];
        next = next_point(rest);
        if let Some((lat, lon)) = attribute(open, "lat").zip(attribute(open, "lon")) {
            // L'altitude du point : le premier `<ele>` avant le point suivant.
            let elevation = element(&rest[..next.unwrap_or(rest.len())], "ele");
            return Some((GeoPoint::new(lat, lon), elevation));
        }
    })
}

/// La position d'une balise ouvrante `<name` ou `<ns:name`, insensible à la casse.
fn find_tag(haystack: &str, name: &str) -> Option<usize> {
    haystack.match_indices('<').map(|(at, _)| at).find(|at| {
        let after = &haystack[at + 1..];
        // Un préfixe d'espace de noms tient en onze caractères.
        let colon = after.bytes().take(12).position(|b| b == b':');
        let after = match colon {
            Some(colon) if !after[..colon].contains(['<', ' ', '>', '/']) => &after[colon + 1..],
            _ => after,
        };
        after
            .get(..name.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(name))
            && after[name.len()..].starts_with(|c: char| c.is_whitespace() || c == '>' || c == '/')
    })
}

/// `lat="43.55"` → `43.55`. Les deux guillemets sont acceptés, comme en XML.
fn attribute(open_tag: &str, name: &str) -> Option<f64> {
    let lowered = open_tag.to_lowercase();
    let at = lowered.find(&format!("{name}="))? + name.len() + 1;
    let rest = open_tag[at..].trim_start();
    let quote = rest.chars().next()?;
    if quote != '"' && quote != '\'' {
        return None;
    }
    let value = &rest[1..];
    let end = value.find(quote)?;
    value[..end].trim().parse().ok()
}

/// Le contenu du premier `<name>…</name>`, en nombre.
fn element(xml: &str, name: &str) -> Option<f64> {
    let at = find_tag(xml, name)?;
    let open_end = xml[at..].find('>')? + at + 1;
    let close = xml[open_end..].find('<')? + open_end;
    xml[open_end..close].trim().parse().ok()
}

/// Le texte du premier `<name>…</name>`, entités XML de base décodées, ou `None` s'il est vide.
fn name(xml: &str) -> Option<String> {
    let at = find_tag(xml, "name")?;
    let open_end = xml[at..].find('>')? + at + 1;
    let close = xml[open_end..].find('<')? + open_end;
    let text = xml[open_end..close]
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&");
    let text = text.trim();
    (!text.is_empty()).then(|| text.chars().take(60).collect())
}

/// Distance orthodromique entre deux points, en mètres.
fn haversine_m(a: GeoPoint, b: GeoPoint) -> f64 {
    let (lat1, lat2) = (a.lat.to_radians(), b.lat.to_radians());
    let dlat = lat2 - lat1;
    let dlng = (b.lng - a.lng).to_radians();
    let h = (dlat / 2.0).sin().powi(2) + lat1.cos() * lat2.cos() * (dlng / 2.0).sin().powi(2);
    2.0 * EARTH_RADIUS_M * h.sqrt().asin()
}

/// Distance d'un point au segment `[start, end]`, en mètres — approximation plane, suffisante
/// aux échelles d'une randonnée.
fn perpendicular_m(point: GeoPoint, start: GeoPoint, end: GeoPoint) -> f64 {
    let scale = point.lat.to_radians().cos();
    let (px, py) = ((point.lng - start.lng) * scale, point.lat - start.lat);
    let (sx, sy) = ((end.lng - start.lng) * scale, end.lat - start.lat);
    let length2 = sx * sx + sy * sy;
    if length2 == 0.0 {
        return haversine_m(point, start);
    }
    let t = ((px * sx + py * sy) / length2).clamp(0.0, 1.0);
    let closest = GeoPoint::new(
        start.lat + t * sy,
        start.lng + t * sx / scale.max(f64::EPSILON),
    );
    haversine_m(point, closest)
}

/// Douglas-Peucker : garde les points qui changent la forme, jette ceux qui la répètent.
fn simplify(points: &[GeoPoint], tolerance_m: f64) -> Vec<GeoPoint> {
    if points.len() < 3 {
        return points.to_vec();
    }
    let (first, last) = (points[0], points[points.len() - 1]);
    let (index, worst) = points[1..points.len() - 1]
        .iter()
        .enumerate()
        .map(|(i, p)| (i + 1, perpendicular_m(*p, first, last)))
        .fold(
            (0usize, 0.0f64),
            |acc, cur| if cur.1 > acc.1 { cur } else { acc },
        );

    if worst <= tolerance_m {
        return vec![first, last];
    }
    let mut left = simplify(&points[..=index], tolerance_m);
    let right = simplify(&points[index..], tolerance_m);
    left.pop();
    left.extend(right);
    left
}

/// Simplifie jusqu'à tenir sous [`MAX_POINTS`], en relâchant la tolérance.
///
/// Une trace d'un GPS de montre porte un point par seconde : des dizaines de milliers pour une
/// journée. Les envoyer tous au livret coûterait plus que la carte elle-même, et ne se verrait pas.
fn simplify_to_budget(points: &[GeoPoint]) -> Vec<GeoPoint> {
    let mut tolerance = 5.0;
    let mut kept = simplify(points, tolerance);
    while kept.len() > MAX_POINTS && tolerance < 2_000.0 {
        tolerance *= 2.0;
        kept = simplify(points, tolerance);
    }
    kept
}

/// Le plafond d'une trace déposée (spec §2.1).
pub const MAX_BYTES: usize = 5 * 1024 * 1024;

/// Pourquoi une trace déposée est refusée : la clé du message, ou `None` quand elle est bonne.
///
/// Un document qui déclare un DOCTYPE ou une entité est refusé même si ses points se lisent : la
/// spec veut un XML sans entité externe, et un GPX n'en a jamais besoin.
pub fn refusal(bytes: &[u8]) -> Option<&'static str> {
    if bytes.len() > MAX_BYTES {
        return Some("host.trails.gpx.tooLarge");
    }
    let xml = String::from_utf8_lossy(bytes);
    let lowered = xml.to_lowercase();
    let valid = !lowered.contains("<!doctype")
        && !lowered.contains("<!entity")
        && find_tag(&xml, "gpx").is_some()
        && read_points(&xml).nth(1).is_some();
    (!valid).then_some("host.trails.gpx.invalid")
}

/// Lit une trace GPX. `None` quand le fichier ne porte pas deux points lisibles — il n'y a alors
/// pas de tracé à dessiner, et la fiche montre son seul départ.
pub fn read(xml: &str) -> Option<Track> {
    let raw: Vec<_> = read_points(xml).collect();
    if raw.len() < 2 {
        return None;
    }

    let distance_m: f64 = raw
        .windows(2)
        .map(|pair| haversine_m(pair[0].0, pair[1].0))
        .sum();

    // Dénivelé positif : on ne somme que les montées, et on ignore les sautes du GPS sous le mètre.
    let mut climb = 0.0;
    let mut previous: Option<f64> = None;
    for (_, elevation) in &raw {
        if let Some(current) = *elevation {
            if let Some(before) = previous {
                let delta = current - before;
                if delta > 1.0 {
                    climb += delta;
                }
            }
            previous = Some(current);
        }
    }

    let start = raw[0].0;
    let finish = raw[raw.len() - 1].0;
    let shape = if haversine_m(start, finish) <= LOOP_TOLERANCE_M {
        "loop"
    } else {
        "round_trip"
    };

    let points: Vec<GeoPoint> = raw.iter().map(|(point, _)| *point).collect();
    // Le nom avant le premier point : celui de la trace ou de ses métadonnées, pas d'un point.
    let head = find_tag(xml, "trkpt")
        .or_else(|| find_tag(xml, "rtept"))
        .unwrap_or(xml.len());
    Some(Track {
        has_elevation: raw.iter().any(|(_, elevation)| elevation.is_some()),
        name: name(&xml[..head]),
        points: simplify_to_budget(&points),
        distance_km: distance_m / 1000.0,
        elevation_m: climb,
        shape,
    })
}
