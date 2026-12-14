// Generated from the OpenAPI spec. Do not edit.

/// An address from Danmarks Adresseregister (DAR), the official Danish address register maintained by the municipalities and distributed by Styrelsen for Dataforsyning og Infrastruktur (SDFI).
///
/// Covers both access addresses (`adgangsadresser`, a building entrance) and unit addresses (`adresser`, a flat or office within a building). Access addresses carry no floor, door, `kvh` or `adgangsadresse_*` values, which the API returns as empty strings.
///
/// Field names follow the Danish source. Fields the source spells with ASCII substitutions (`aendret`, `dor`) are returned with their Danish characters (`ændret`, `dør`).
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct SdfiAddress {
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
    /// 3-letter country code (ISO 3166-1)
    ///
    ///
    /// Always sent by the API.
    pub country_iso: Option<String>,
    /// 2-letter country code (ISO 3166-1)
    ///
    ///
    /// Always sent by the API.
    pub country_iso_2: Option<String>,
    /// House number uniquely identifying the address along the street. Same value as `husnr`.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub address: Option<String>,
    /// First address line: street name and house number, followed by floor and door for a unit address.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub line_1: Option<String>,
    /// Second address line: the supplementary city name (`supplerendebynavn`) where present.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub line_2: Option<String>,
    /// Language represented by 2-letter ISO Code (639-1)
    ///
    ///
    /// Always sent by the API.
    pub language: Option<serde_json::Value>,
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
    /// Unique address identifier assigned by the data supplier.
    ///
    ///
    /// Always sent by the API.
    pub adresse_id: Option<String>,
    /// Unique composite key for the address, containing codes for the municipality, road section, house number, floor and door.
    ///
    ///
    /// Always sent by the API.
    pub kvhx: Option<String>,
    /// Composite key for the address, containing codes for the municipality, road section and house number.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub kvh: Option<String>,
    /// Indicates whether the address is an access address.
    ///
    ///
    /// Always sent by the API.
    pub adgangsadresse: Option<bool>,
    /// `1` = final address, `3` = provisional address.
    ///
    ///
    /// Always sent by the API.
    pub status: Option<String>,
    /// Status of the address indicated by the status code in Danmarks Adresseregister (DAR): `2` = provisional, `3` = valid, `4` = retired, `5` = suspended.
    ///
    ///
    /// Always sent by the API.
    pub darstatus: Option<String>,
    /// Date and time of address creation in Danmarks Adresseregister (DAR).
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub oprettet: Option<String>,
    /// Date and time of the last change to the address in Danmarks Adresseregister (DAR).
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub ændret: Option<String>,
    /// Date and time at which the address became valid.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub ikrafttrædelse: Option<String>,
    /// Date and time from which the address is retired or suspended (may be in the future).
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub nedlagt: Option<String>,
    /// Four-digit street identifier.
    ///
    ///
    /// Always sent by the API.
    pub vejkode: Option<String>,
    /// Street name.
    ///
    ///
    /// Always sent by the API.
    pub vejnavn: Option<String>,
    /// A possibly shortened version of the street name of no more than 20 characters, used where there is no space for the full street name.
    ///
    ///
    /// Always sent by the API.
    pub adresseringsvejnavn: Option<String>,
    /// House number.
    ///
    ///
    /// Always sent by the API.
    pub husnr: Option<String>,
    /// Floor designation.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub etage: Option<String>,
    /// Door designation.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub dør: Option<String>,
    /// Unique identifier in Danmarks Administrative Geografiske Inddeling (DAGI) of the supplementary town or city name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub supplerendebynavn_dagi_id: Option<String>,
    /// Supplementary city name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub supplerendebynavn: Option<String>,
    /// Postal code.
    ///
    ///
    /// Always sent by the API.
    pub postnr: Option<String>,
    /// The city or district name associated with the postal code.
    ///
    ///
    /// Always sent by the API.
    pub postnrnavn: Option<String>,
    /// Bulk recipient postal code (company postal code) which is associated with the address.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub stormodtagerpostnr: Option<String>,
    /// The city or district name associated with the bulk recipient postal code.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub stormodtagerpostnrnavn: Option<String>,
    /// Full text of postal address.
    ///
    ///
    /// Always sent by the API.
    pub betegnelse: Option<String>,
    /// Date and time of the last change to the address point.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub adressepunktændringsdato: Option<String>,
    /// Easting coordinate for the address in the ETRS89 system.
    ///
    ///
    /// Always sent by the API.
    pub etrs89koordinat_øst: Option<String>,
    /// Northing coordinate for the address in the ETRS89 system.
    ///
    ///
    /// Always sent by the API.
    pub etrs89koordinat_nord: Option<String>,
    /// Latitude of the address in the WGS84 system.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub wgs84koordinat_bredde: Option<crate::StringOrNumber>,
    /// Longitude of the address in the WGS84 system.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub wgs84koordinat_længde: Option<crate::StringOrNumber>,
    /// Height in metres from the mean water level in the seas on Denmark's coasts to ground level at the address, calculated according to the Danish Vertical Reference 1990 (DVR90).
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub højde: Option<String>,
    /// Code indicating the accuracy of the address point. `A` = accurate to within 2 metres, `B` = accurate to within 100 metres, `U` = no address point.
    ///
    ///
    /// Always sent by the API.
    pub nøjagtighed: Option<String>,
    /// Code indicating the source of the address point.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub kilde: Option<String>,
    /// Technical classification code for the location of an address point.
    ///
    ///
    /// Always sent by the API.
    pub tekniskstandard: Option<String>,
    /// Orientation for an address in gons, where a full circle is divided into 400 gons.
    ///
    ///
    /// Always sent by the API.
    pub tekstretning: Option<String>,
    /// Identifier of the 100m cell in which the address is located in Det Danske Kvadratnet (DDKN).
    ///
    ///
    /// Always sent by the API.
    pub ddkn_m100: Option<String>,
    /// Identifier of the 1km cell in which the address is located in Det Danske Kvadratnet (DDKN).
    ///
    ///
    /// Always sent by the API.
    pub ddkn_km1: Option<String>,
    /// Identifier of the 10km cell in which the address is located in Det Danske Kvadratnet (DDKN).
    ///
    ///
    /// Always sent by the API.
    pub ddkn_km10: Option<String>,
    /// Four-digit identifier of the municipality in which the address is located.
    ///
    ///
    /// Always sent by the API.
    pub kommunekode: Option<String>,
    /// Name of the municipality in which the address is located.
    ///
    ///
    /// Always sent by the API.
    pub kommunenavn: Option<String>,
    /// NUTS 3 code of the province in which the address is located.
    ///
    ///
    /// Always sent by the API.
    pub landsdelsnuts3: Option<String>,
    /// Name of the province in which the address is located.
    ///
    ///
    /// Always sent by the API.
    pub landsdelsnavn: Option<String>,
    /// Four-digit identifier of the region in which the address is located.
    ///
    ///
    /// Always sent by the API.
    pub regionskode: Option<String>,
    /// Name of the region in which the address is located.
    ///
    ///
    /// Always sent by the API.
    pub regionsnavn: Option<String>,
    /// Identifier of the polling district in which the address is located.
    ///
    ///
    /// Always sent by the API.
    pub afstemningsområdenummer: Option<String>,
    /// Unique name of the polling district in which the address is located.
    ///
    ///
    /// Always sent by the API.
    pub afstemningsområdenavn: Option<String>,
    /// Identifier of the parish council polling district in which the address is located.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub menighedsrådsafstemningsområdenummer: Option<String>,
    /// Name of the parish council polling district in which the address is located.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub menighedsrådsafstemningsområdenavn: Option<String>,
    /// Identifier of the local electoral district in which the address is located.
    ///
    ///
    /// Always sent by the API.
    pub opstillingskredskode: Option<String>,
    /// Name of the local electoral district in which the address is located.
    ///
    ///
    /// Always sent by the API.
    pub opstillingskredsnavn: Option<String>,
    /// Identifier of the regional electoral district in which the address is located.
    ///
    ///
    /// Always sent by the API.
    pub storkredsnummer: Option<String>,
    /// Name of the regional electoral district in which the address is located.
    ///
    ///
    /// Always sent by the API.
    pub storkredsnavn: Option<String>,
    /// Letter identifier of the national electoral district in which the address is located: `A`, `B` or `C`.
    ///
    ///
    /// Always sent by the API.
    pub valglandsdelsbogstav: Option<String>,
    /// Name of the national electoral district in which the address is located.
    ///
    ///
    /// Always sent by the API.
    pub valglandsdelsnavn: Option<String>,
    /// Identifier of the parish in which the address is located.
    ///
    ///
    /// Always sent by the API.
    pub sognekode: Option<String>,
    /// Name of the parish in which the address is located.
    ///
    ///
    /// Always sent by the API.
    pub sognenavn: Option<String>,
    /// Identifier of the police district in which the address is located.
    ///
    ///
    /// Always sent by the API.
    pub politikredskode: Option<String>,
    /// Name of the police district in which the address is located.
    ///
    ///
    /// Always sent by the API.
    pub politikredsnavn: Option<String>,
    /// Four-digit identifier of the judicial district in which the address is located.
    ///
    ///
    /// Always sent by the API.
    pub retskredskode: Option<String>,
    /// Name of the judicial district in which the address is located.
    ///
    ///
    /// Always sent by the API.
    pub retskredsnavn: Option<String>,
    /// Identifier of a cadastral unit with a single owner.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub jordstykke_ejerlavkode: Option<String>,
    /// Name of a cadastral unit with a single owner.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub jordstykke_ejerlavnavn: Option<String>,
    /// Cadastre identifier for the plot of land on which the address is located, consisting of up to 7 characters.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub jordstykke_matrikelnr: Option<String>,
    /// Identifier for the property from the Ejendomsstamregisteret (ESR) property register, corresponding to the plot of land associated with the address, consisting of up to 7 characters.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub jordstykke_esrejendomsnr: Option<String>,
    /// Identifier of a cadastral unit with a single owner (deprecated).
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub ejerlavkode: Option<String>,
    /// Name of a cadastral unit with a single owner (deprecated).
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub ejerlavnavn: Option<String>,
    /// Cadastre identifier for the plot of land on which the address is located, consisting of up to 7 characters.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub matrikelnr: Option<String>,
    /// Identifier for the property from the Ejendomsstamregisteret (ESR) property register, corresponding to the plot of land associated with the address, consisting of up to 7 characters.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub esrejendomsnr: Option<String>,
    /// Status of the address zone: `Byzone`, `Sommerhusområde` or `Landzone`.
    ///
    ///
    /// Always sent by the API.
    pub zone: Option<String>,
    /// Indicates whether the address is connected by a bridge.
    ///
    ///
    /// Always sent by the API.
    pub brofast: Option<bool>,
    /// Identifier of the access address associated with the address.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub adgangsadresseid: Option<String>,
    /// Identifier of the access point for the address.
    ///
    ///
    /// Always sent by the API.
    pub adgangspunktid: Option<String>,
    /// Identifier of the named road on which the access address is located.
    ///
    ///
    /// Always sent by the API.
    pub navngivenvej_id: Option<String>,
    /// Status of the access address associated with the address: `1` = final address, `3` = provisional address.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub adgangsadresse_status: Option<String>,
    /// Status of the access address indicated by the status code in Danmarks Adresseregister (DAR): `2` = provisional, `3` = valid, `4` = retired, `5` = suspended.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub adgangsadresse_darstatus: Option<String>,
    /// Date and time of the creation of the access address associated with the address.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub adgangsadresse_oprettet: Option<String>,
    /// Date and time of the last change to the access address associated with the address.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub adgangsadresse_ændret: Option<String>,
    /// Date and time at which the access address became valid.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub adgangsadresse_ikrafttrædelse: Option<String>,
    /// Date and time from which the access address is retired or suspended (may be in the future).
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub adgangsadresse_nedlagt: Option<String>,
    /// Unique identifier of the geographic point on the road network that represents the starting point of the access route leading to the access point for the address.
    ///
    ///
    /// Always sent by the API.
    pub vejpunkt_id: Option<String>,
    /// Date and time of the last change in Danmarks Adresseregister (DAR) to the geographic point on the road network that represents the starting point of the access route leading to the access point for the address.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub vejpunkt_ændret: Option<String>,
    /// Source of the geographic point on the road network that represents the starting point of the access route leading to the access point for the address.
    ///
    ///
    /// Always sent by the API.
    pub vejpunkt_kilde: Option<String>,
    /// Accuracy of the geographic point on the road network that represents the starting point of the access route leading to the access point for the address: `A` = exact, `B` = approximate.
    ///
    ///
    /// Always sent by the API.
    pub vejpunkt_nøjagtighed: Option<String>,
    /// Technical classification code for the geographic point on the road network that represents the starting point of the access route leading to the access point for the address.
    ///
    ///
    /// Always sent by the API.
    pub vejpunkt_tekniskstandard: Option<String>,
    /// Longitude in the WGS84 system of the geographic point on the road network that represents the starting point of the access route leading to the access point for the address.
    ///
    ///
    /// Always sent by the API.
    pub vejpunkt_x: Option<String>,
    /// Latitude in the WGS84 system of the geographic point on the road network that represents the starting point of the access route leading to the access point for the address.
    ///
    ///
    /// Always sent by the API.
    pub vejpunkt_y: Option<String>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for SdfiAddress {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            id: crate::runtime::take(&mut m, "id"),
            dataset: crate::runtime::take(&mut m, "dataset"),
            country: crate::runtime::take(&mut m, "country"),
            country_iso: crate::runtime::take(&mut m, "country_iso"),
            country_iso_2: crate::runtime::take(&mut m, "country_iso_2"),
            address: crate::runtime::take(&mut m, "address"),
            line_1: crate::runtime::take(&mut m, "line_1"),
            line_2: crate::runtime::take(&mut m, "line_2"),
            language: crate::runtime::take(&mut m, "language"),
            latitude: crate::runtime::take(&mut m, "latitude"),
            longitude: crate::runtime::take(&mut m, "longitude"),
            adresse_id: crate::runtime::take(&mut m, "adresse_id"),
            kvhx: crate::runtime::take(&mut m, "kvhx"),
            kvh: crate::runtime::take(&mut m, "kvh"),
            adgangsadresse: crate::runtime::take(&mut m, "adgangsadresse"),
            status: crate::runtime::take(&mut m, "status"),
            darstatus: crate::runtime::take(&mut m, "darstatus"),
            oprettet: crate::runtime::take(&mut m, "oprettet"),
            ændret: crate::runtime::take(&mut m, "ændret"),
            ikrafttrædelse: crate::runtime::take(&mut m, "ikrafttrædelse"),
            nedlagt: crate::runtime::take(&mut m, "nedlagt"),
            vejkode: crate::runtime::take(&mut m, "vejkode"),
            vejnavn: crate::runtime::take(&mut m, "vejnavn"),
            adresseringsvejnavn: crate::runtime::take(&mut m, "adresseringsvejnavn"),
            husnr: crate::runtime::take(&mut m, "husnr"),
            etage: crate::runtime::take(&mut m, "etage"),
            dør: crate::runtime::take(&mut m, "dør"),
            supplerendebynavn_dagi_id: crate::runtime::take(&mut m, "supplerendebynavn_dagi_id"),
            supplerendebynavn: crate::runtime::take(&mut m, "supplerendebynavn"),
            postnr: crate::runtime::take(&mut m, "postnr"),
            postnrnavn: crate::runtime::take(&mut m, "postnrnavn"),
            stormodtagerpostnr: crate::runtime::take(&mut m, "stormodtagerpostnr"),
            stormodtagerpostnrnavn: crate::runtime::take(&mut m, "stormodtagerpostnrnavn"),
            betegnelse: crate::runtime::take(&mut m, "betegnelse"),
            adressepunktændringsdato: crate::runtime::take(&mut m, "adressepunktændringsdato"),
            etrs89koordinat_øst: crate::runtime::take(&mut m, "etrs89koordinat_øst"),
            etrs89koordinat_nord: crate::runtime::take(&mut m, "etrs89koordinat_nord"),
            wgs84koordinat_bredde: crate::runtime::take(&mut m, "wgs84koordinat_bredde"),
            wgs84koordinat_længde: crate::runtime::take(&mut m, "wgs84koordinat_længde"),
            højde: crate::runtime::take(&mut m, "højde"),
            nøjagtighed: crate::runtime::take(&mut m, "nøjagtighed"),
            kilde: crate::runtime::take(&mut m, "kilde"),
            tekniskstandard: crate::runtime::take(&mut m, "tekniskstandard"),
            tekstretning: crate::runtime::take(&mut m, "tekstretning"),
            ddkn_m100: crate::runtime::take(&mut m, "ddkn_m100"),
            ddkn_km1: crate::runtime::take(&mut m, "ddkn_km1"),
            ddkn_km10: crate::runtime::take(&mut m, "ddkn_km10"),
            kommunekode: crate::runtime::take(&mut m, "kommunekode"),
            kommunenavn: crate::runtime::take(&mut m, "kommunenavn"),
            landsdelsnuts3: crate::runtime::take(&mut m, "landsdelsnuts3"),
            landsdelsnavn: crate::runtime::take(&mut m, "landsdelsnavn"),
            regionskode: crate::runtime::take(&mut m, "regionskode"),
            regionsnavn: crate::runtime::take(&mut m, "regionsnavn"),
            afstemningsområdenummer: crate::runtime::take(&mut m, "afstemningsområdenummer"),
            afstemningsområdenavn: crate::runtime::take(&mut m, "afstemningsområdenavn"),
            menighedsrådsafstemningsområdenummer: crate::runtime::take(
                &mut m,
                "menighedsrådsafstemningsområdenummer",
            ),
            menighedsrådsafstemningsområdenavn: crate::runtime::take(
                &mut m,
                "menighedsrådsafstemningsområdenavn",
            ),
            opstillingskredskode: crate::runtime::take(&mut m, "opstillingskredskode"),
            opstillingskredsnavn: crate::runtime::take(&mut m, "opstillingskredsnavn"),
            storkredsnummer: crate::runtime::take(&mut m, "storkredsnummer"),
            storkredsnavn: crate::runtime::take(&mut m, "storkredsnavn"),
            valglandsdelsbogstav: crate::runtime::take(&mut m, "valglandsdelsbogstav"),
            valglandsdelsnavn: crate::runtime::take(&mut m, "valglandsdelsnavn"),
            sognekode: crate::runtime::take(&mut m, "sognekode"),
            sognenavn: crate::runtime::take(&mut m, "sognenavn"),
            politikredskode: crate::runtime::take(&mut m, "politikredskode"),
            politikredsnavn: crate::runtime::take(&mut m, "politikredsnavn"),
            retskredskode: crate::runtime::take(&mut m, "retskredskode"),
            retskredsnavn: crate::runtime::take(&mut m, "retskredsnavn"),
            jordstykke_ejerlavkode: crate::runtime::take(&mut m, "jordstykke_ejerlavkode"),
            jordstykke_ejerlavnavn: crate::runtime::take(&mut m, "jordstykke_ejerlavnavn"),
            jordstykke_matrikelnr: crate::runtime::take(&mut m, "jordstykke_matrikelnr"),
            jordstykke_esrejendomsnr: crate::runtime::take(&mut m, "jordstykke_esrejendomsnr"),
            ejerlavkode: crate::runtime::take(&mut m, "ejerlavkode"),
            ejerlavnavn: crate::runtime::take(&mut m, "ejerlavnavn"),
            matrikelnr: crate::runtime::take(&mut m, "matrikelnr"),
            esrejendomsnr: crate::runtime::take(&mut m, "esrejendomsnr"),
            zone: crate::runtime::take(&mut m, "zone"),
            brofast: crate::runtime::take(&mut m, "brofast"),
            adgangsadresseid: crate::runtime::take(&mut m, "adgangsadresseid"),
            adgangspunktid: crate::runtime::take(&mut m, "adgangspunktid"),
            navngivenvej_id: crate::runtime::take(&mut m, "navngivenvej_id"),
            adgangsadresse_status: crate::runtime::take(&mut m, "adgangsadresse_status"),
            adgangsadresse_darstatus: crate::runtime::take(&mut m, "adgangsadresse_darstatus"),
            adgangsadresse_oprettet: crate::runtime::take(&mut m, "adgangsadresse_oprettet"),
            adgangsadresse_ændret: crate::runtime::take(&mut m, "adgangsadresse_ændret"),
            adgangsadresse_ikrafttrædelse: crate::runtime::take(
                &mut m,
                "adgangsadresse_ikrafttrædelse",
            ),
            adgangsadresse_nedlagt: crate::runtime::take(&mut m, "adgangsadresse_nedlagt"),
            vejpunkt_id: crate::runtime::take(&mut m, "vejpunkt_id"),
            vejpunkt_ændret: crate::runtime::take(&mut m, "vejpunkt_ændret"),
            vejpunkt_kilde: crate::runtime::take(&mut m, "vejpunkt_kilde"),
            vejpunkt_nøjagtighed: crate::runtime::take(&mut m, "vejpunkt_nøjagtighed"),
            vejpunkt_tekniskstandard: crate::runtime::take(&mut m, "vejpunkt_tekniskstandard"),
            vejpunkt_x: crate::runtime::take(&mut m, "vejpunkt_x"),
            vejpunkt_y: crate::runtime::take(&mut m, "vejpunkt_y"),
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
        crate::runtime::put(&mut m, "address", &self.address);
        crate::runtime::put(&mut m, "line_1", &self.line_1);
        crate::runtime::put(&mut m, "line_2", &self.line_2);
        crate::runtime::put(&mut m, "language", &self.language);
        crate::runtime::put(&mut m, "latitude", &self.latitude);
        crate::runtime::put(&mut m, "longitude", &self.longitude);
        crate::runtime::put(&mut m, "adresse_id", &self.adresse_id);
        crate::runtime::put(&mut m, "kvhx", &self.kvhx);
        crate::runtime::put(&mut m, "kvh", &self.kvh);
        crate::runtime::put(&mut m, "adgangsadresse", &self.adgangsadresse);
        crate::runtime::put(&mut m, "status", &self.status);
        crate::runtime::put(&mut m, "darstatus", &self.darstatus);
        crate::runtime::put(&mut m, "oprettet", &self.oprettet);
        crate::runtime::put(&mut m, "ændret", &self.ændret);
        crate::runtime::put(&mut m, "ikrafttrædelse", &self.ikrafttrædelse);
        crate::runtime::put(&mut m, "nedlagt", &self.nedlagt);
        crate::runtime::put(&mut m, "vejkode", &self.vejkode);
        crate::runtime::put(&mut m, "vejnavn", &self.vejnavn);
        crate::runtime::put(&mut m, "adresseringsvejnavn", &self.adresseringsvejnavn);
        crate::runtime::put(&mut m, "husnr", &self.husnr);
        crate::runtime::put(&mut m, "etage", &self.etage);
        crate::runtime::put(&mut m, "dør", &self.dør);
        crate::runtime::put(
            &mut m,
            "supplerendebynavn_dagi_id",
            &self.supplerendebynavn_dagi_id,
        );
        crate::runtime::put(&mut m, "supplerendebynavn", &self.supplerendebynavn);
        crate::runtime::put(&mut m, "postnr", &self.postnr);
        crate::runtime::put(&mut m, "postnrnavn", &self.postnrnavn);
        crate::runtime::put(&mut m, "stormodtagerpostnr", &self.stormodtagerpostnr);
        crate::runtime::put(
            &mut m,
            "stormodtagerpostnrnavn",
            &self.stormodtagerpostnrnavn,
        );
        crate::runtime::put(&mut m, "betegnelse", &self.betegnelse);
        crate::runtime::put(
            &mut m,
            "adressepunktændringsdato",
            &self.adressepunktændringsdato,
        );
        crate::runtime::put(&mut m, "etrs89koordinat_øst", &self.etrs89koordinat_øst);
        crate::runtime::put(&mut m, "etrs89koordinat_nord", &self.etrs89koordinat_nord);
        crate::runtime::put(&mut m, "wgs84koordinat_bredde", &self.wgs84koordinat_bredde);
        crate::runtime::put(&mut m, "wgs84koordinat_længde", &self.wgs84koordinat_længde);
        crate::runtime::put(&mut m, "højde", &self.højde);
        crate::runtime::put(&mut m, "nøjagtighed", &self.nøjagtighed);
        crate::runtime::put(&mut m, "kilde", &self.kilde);
        crate::runtime::put(&mut m, "tekniskstandard", &self.tekniskstandard);
        crate::runtime::put(&mut m, "tekstretning", &self.tekstretning);
        crate::runtime::put(&mut m, "ddkn_m100", &self.ddkn_m100);
        crate::runtime::put(&mut m, "ddkn_km1", &self.ddkn_km1);
        crate::runtime::put(&mut m, "ddkn_km10", &self.ddkn_km10);
        crate::runtime::put(&mut m, "kommunekode", &self.kommunekode);
        crate::runtime::put(&mut m, "kommunenavn", &self.kommunenavn);
        crate::runtime::put(&mut m, "landsdelsnuts3", &self.landsdelsnuts3);
        crate::runtime::put(&mut m, "landsdelsnavn", &self.landsdelsnavn);
        crate::runtime::put(&mut m, "regionskode", &self.regionskode);
        crate::runtime::put(&mut m, "regionsnavn", &self.regionsnavn);
        crate::runtime::put(
            &mut m,
            "afstemningsområdenummer",
            &self.afstemningsområdenummer,
        );
        crate::runtime::put(&mut m, "afstemningsområdenavn", &self.afstemningsområdenavn);
        crate::runtime::put(
            &mut m,
            "menighedsrådsafstemningsområdenummer",
            &self.menighedsrådsafstemningsområdenummer,
        );
        crate::runtime::put(
            &mut m,
            "menighedsrådsafstemningsområdenavn",
            &self.menighedsrådsafstemningsområdenavn,
        );
        crate::runtime::put(&mut m, "opstillingskredskode", &self.opstillingskredskode);
        crate::runtime::put(&mut m, "opstillingskredsnavn", &self.opstillingskredsnavn);
        crate::runtime::put(&mut m, "storkredsnummer", &self.storkredsnummer);
        crate::runtime::put(&mut m, "storkredsnavn", &self.storkredsnavn);
        crate::runtime::put(&mut m, "valglandsdelsbogstav", &self.valglandsdelsbogstav);
        crate::runtime::put(&mut m, "valglandsdelsnavn", &self.valglandsdelsnavn);
        crate::runtime::put(&mut m, "sognekode", &self.sognekode);
        crate::runtime::put(&mut m, "sognenavn", &self.sognenavn);
        crate::runtime::put(&mut m, "politikredskode", &self.politikredskode);
        crate::runtime::put(&mut m, "politikredsnavn", &self.politikredsnavn);
        crate::runtime::put(&mut m, "retskredskode", &self.retskredskode);
        crate::runtime::put(&mut m, "retskredsnavn", &self.retskredsnavn);
        crate::runtime::put(
            &mut m,
            "jordstykke_ejerlavkode",
            &self.jordstykke_ejerlavkode,
        );
        crate::runtime::put(
            &mut m,
            "jordstykke_ejerlavnavn",
            &self.jordstykke_ejerlavnavn,
        );
        crate::runtime::put(&mut m, "jordstykke_matrikelnr", &self.jordstykke_matrikelnr);
        crate::runtime::put(
            &mut m,
            "jordstykke_esrejendomsnr",
            &self.jordstykke_esrejendomsnr,
        );
        crate::runtime::put(&mut m, "ejerlavkode", &self.ejerlavkode);
        crate::runtime::put(&mut m, "ejerlavnavn", &self.ejerlavnavn);
        crate::runtime::put(&mut m, "matrikelnr", &self.matrikelnr);
        crate::runtime::put(&mut m, "esrejendomsnr", &self.esrejendomsnr);
        crate::runtime::put(&mut m, "zone", &self.zone);
        crate::runtime::put(&mut m, "brofast", &self.brofast);
        crate::runtime::put(&mut m, "adgangsadresseid", &self.adgangsadresseid);
        crate::runtime::put(&mut m, "adgangspunktid", &self.adgangspunktid);
        crate::runtime::put(&mut m, "navngivenvej_id", &self.navngivenvej_id);
        crate::runtime::put(&mut m, "adgangsadresse_status", &self.adgangsadresse_status);
        crate::runtime::put(
            &mut m,
            "adgangsadresse_darstatus",
            &self.adgangsadresse_darstatus,
        );
        crate::runtime::put(
            &mut m,
            "adgangsadresse_oprettet",
            &self.adgangsadresse_oprettet,
        );
        crate::runtime::put(&mut m, "adgangsadresse_ændret", &self.adgangsadresse_ændret);
        crate::runtime::put(
            &mut m,
            "adgangsadresse_ikrafttrædelse",
            &self.adgangsadresse_ikrafttrædelse,
        );
        crate::runtime::put(
            &mut m,
            "adgangsadresse_nedlagt",
            &self.adgangsadresse_nedlagt,
        );
        crate::runtime::put(&mut m, "vejpunkt_id", &self.vejpunkt_id);
        crate::runtime::put(&mut m, "vejpunkt_ændret", &self.vejpunkt_ændret);
        crate::runtime::put(&mut m, "vejpunkt_kilde", &self.vejpunkt_kilde);
        crate::runtime::put(&mut m, "vejpunkt_nøjagtighed", &self.vejpunkt_nøjagtighed);
        crate::runtime::put(
            &mut m,
            "vejpunkt_tekniskstandard",
            &self.vejpunkt_tekniskstandard,
        );
        crate::runtime::put(&mut m, "vejpunkt_x", &self.vejpunkt_x);
        crate::runtime::put(&mut m, "vejpunkt_y", &self.vejpunkt_y);
        m
    }
}

crate::runtime::object_serde!(SdfiAddress);
