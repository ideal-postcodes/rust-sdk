// Generated from the OpenAPI spec. Do not edit.

/// Address from France's Base Adresse Nationale (BAN), the official open national
/// address database published via Etalab.
///
/// BAN reaches house-number level only (`numero` + street + commune) - it carries
/// no sub-premise (unit, floor, building) data.
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct BanAddress {
    /// Globally unique internally generated identifier for an address
    ///
    /// Always sent by the API.
    pub id: Option<String>,
    /// Always sent by the API.
    pub dataset: Option<String>,
    /// Full country names (ISO 3166)
    ///
    ///
    /// Always sent by the API.
    pub country: Option<String>,
    /// 3 letter country code (ISO 3166-1)
    ///
    ///
    /// Always sent by the API.
    pub country_iso: Option<String>,
    /// 2 letter country code (ISO 3166-1)
    ///
    ///
    /// Always sent by the API.
    pub country_iso_2: Option<String>,
    /// Language represented by 2 letter ISO Code (639-1)
    ///
    ///
    /// Always sent by the API.
    pub language: Option<String>,
    /// The house number of the address (`numero`), without any suffix.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub address: Option<String>,
    /// First address line (house number, suffix, and street name).
    ///
    /// Can be `null` if not present.
    pub line_1: Option<String>,
    /// Second address line (postcode and municipality name).
    ///
    /// Can be `null` if not present.
    pub line_2: Option<String>,
    /// The latitude of the address or postcode (WGS84).
    ///
    /// Can be a positive or negative decimal. E.g. `51.5083983`.
    ///
    /// Returns an empty string if no location data is available.
    ///
    /// Always sent by the API.
    pub latitude: Option<crate::StringOrNumber>,
    /// The longitude of the address or postcode (WGS84).
    ///
    /// Can be a positive or negative decimal. E.g. -0.1283983
    ///
    /// Returns an empty string if no location data is available.
    ///
    /// Always sent by the API.
    pub longitude: Option<crate::StringOrNumber>,
    /// FANTOIR street identifier
    pub id_fantoir: Option<String>,
    /// House number
    pub numero: Option<i64>,
    /// House number suffix / répétition (`bis`, `ter`, `quater`, etc.)
    pub rep: Option<String>,
    /// Street name
    ///
    ///
    /// Always sent by the API.
    pub nom_voie: Option<String>,
    /// 5-digit postal code
    pub code_postal: Option<String>,
    /// INSEE commune code (2-digit département + 3-digit commune)
    ///
    ///
    /// Always sent by the API.
    pub code_insee: Option<String>,
    /// Municipality name
    ///
    ///
    /// Always sent by the API.
    pub nom_commune: Option<String>,
    /// INSEE code of the pre-fusion commune (for merged municipalities)
    pub code_insee_ancienne_commune: Option<String>,
    /// Name of the pre-fusion commune (for merged municipalities)
    pub nom_ancienne_commune: Option<String>,
    /// Lambert 93 easting coordinate
    pub x: Option<String>,
    /// Lambert 93 northing coordinate
    pub y: Option<String>,
    /// Longitude (WGS84) as returned from source data
    pub lon: Option<String>,
    /// Latitude (WGS84) as returned from source data
    pub lat: Option<String>,
    /// Positional accuracy type (`entrée`, `bâtiment`, `parcelle`, `délivrance postale`, etc.)
    pub type_position: Option<String>,
    /// Address alias
    pub alias: Option<String>,
    /// Lieu-dit (named place) label
    pub nom_ld: Option<String>,
    /// Postal routing label
    pub libelle_acheminement: Option<String>,
    /// AFNOR-normalised street name
    pub nom_afnor: Option<String>,
    /// Source of position data (`commune`, `IGN`, etc.)
    pub source_position: Option<String>,
    /// Source of street name data
    pub source_nom_voie: Option<String>,
    /// Whether the municipality has certified this address
    pub certification_commune: Option<bool>,
    /// Cadastral parcel reference(s)
    pub cad_parcelles: Option<String>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for BanAddress {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            id: crate::runtime::take(&mut m, "id"),
            dataset: crate::runtime::take(&mut m, "dataset"),
            country: crate::runtime::take(&mut m, "country"),
            country_iso: crate::runtime::take(&mut m, "country_iso"),
            country_iso_2: crate::runtime::take(&mut m, "country_iso_2"),
            language: crate::runtime::take(&mut m, "language"),
            address: crate::runtime::take(&mut m, "address"),
            line_1: crate::runtime::take(&mut m, "line_1"),
            line_2: crate::runtime::take(&mut m, "line_2"),
            latitude: crate::runtime::take(&mut m, "latitude"),
            longitude: crate::runtime::take(&mut m, "longitude"),
            id_fantoir: crate::runtime::take(&mut m, "id_fantoir"),
            numero: crate::runtime::take(&mut m, "numero"),
            rep: crate::runtime::take(&mut m, "rep"),
            nom_voie: crate::runtime::take(&mut m, "nom_voie"),
            code_postal: crate::runtime::take(&mut m, "code_postal"),
            code_insee: crate::runtime::take(&mut m, "code_insee"),
            nom_commune: crate::runtime::take(&mut m, "nom_commune"),
            code_insee_ancienne_commune: crate::runtime::take(
                &mut m,
                "code_insee_ancienne_commune",
            ),
            nom_ancienne_commune: crate::runtime::take(&mut m, "nom_ancienne_commune"),
            x: crate::runtime::take(&mut m, "x"),
            y: crate::runtime::take(&mut m, "y"),
            lon: crate::runtime::take(&mut m, "lon"),
            lat: crate::runtime::take(&mut m, "lat"),
            type_position: crate::runtime::take(&mut m, "type_position"),
            alias: crate::runtime::take(&mut m, "alias"),
            nom_ld: crate::runtime::take(&mut m, "nom_ld"),
            libelle_acheminement: crate::runtime::take(&mut m, "libelle_acheminement"),
            nom_afnor: crate::runtime::take(&mut m, "nom_afnor"),
            source_position: crate::runtime::take(&mut m, "source_position"),
            source_nom_voie: crate::runtime::take(&mut m, "source_nom_voie"),
            certification_commune: crate::runtime::take(&mut m, "certification_commune"),
            cad_parcelles: crate::runtime::take(&mut m, "cad_parcelles"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "id", &self.id);
        crate::runtime::put(&mut m, "dataset", &self.dataset);
        crate::runtime::put(&mut m, "country", &self.country);
        crate::runtime::put(&mut m, "country_iso", &self.country_iso);
        crate::runtime::put(&mut m, "country_iso_2", &self.country_iso_2);
        crate::runtime::put(&mut m, "language", &self.language);
        crate::runtime::put(&mut m, "address", &self.address);
        crate::runtime::put(&mut m, "line_1", &self.line_1);
        crate::runtime::put(&mut m, "line_2", &self.line_2);
        crate::runtime::put(&mut m, "latitude", &self.latitude);
        crate::runtime::put(&mut m, "longitude", &self.longitude);
        crate::runtime::put(&mut m, "id_fantoir", &self.id_fantoir);
        crate::runtime::put(&mut m, "numero", &self.numero);
        crate::runtime::put(&mut m, "rep", &self.rep);
        crate::runtime::put(&mut m, "nom_voie", &self.nom_voie);
        crate::runtime::put(&mut m, "code_postal", &self.code_postal);
        crate::runtime::put(&mut m, "code_insee", &self.code_insee);
        crate::runtime::put(&mut m, "nom_commune", &self.nom_commune);
        crate::runtime::put(
            &mut m,
            "code_insee_ancienne_commune",
            &self.code_insee_ancienne_commune,
        );
        crate::runtime::put(&mut m, "nom_ancienne_commune", &self.nom_ancienne_commune);
        crate::runtime::put(&mut m, "x", &self.x);
        crate::runtime::put(&mut m, "y", &self.y);
        crate::runtime::put(&mut m, "lon", &self.lon);
        crate::runtime::put(&mut m, "lat", &self.lat);
        crate::runtime::put(&mut m, "type_position", &self.type_position);
        crate::runtime::put(&mut m, "alias", &self.alias);
        crate::runtime::put(&mut m, "nom_ld", &self.nom_ld);
        crate::runtime::put(&mut m, "libelle_acheminement", &self.libelle_acheminement);
        crate::runtime::put(&mut m, "nom_afnor", &self.nom_afnor);
        crate::runtime::put(&mut m, "source_position", &self.source_position);
        crate::runtime::put(&mut m, "source_nom_voie", &self.source_nom_voie);
        crate::runtime::put(&mut m, "certification_commune", &self.certification_commune);
        crate::runtime::put(&mut m, "cad_parcelles", &self.cad_parcelles);
        m
    }
}

crate::runtime::object_serde!(BanAddress);
