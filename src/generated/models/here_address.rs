// Generated from the OpenAPI spec. Do not edit.

/// An address from HERE Technologies' map data, covering 230 countries and territories across twelve regional datasets named in `dataset`. Each address carries its address lines, house number (`address`), street name, HERE's administrative hierarchy (`order1_name`, `order2_name`, `order8_name`, `builtup_name`), a postal code where the country has one, display and delivery coordinates and, where HERE holds them, the building, unit, level and unit name. Depth varies by country, from building level down to region level only. HERE refreshes the data quarterly.
///
/// Conventions:
///
/// - A record is one of four kinds, named after the dataset in `id`: `ap` an address point, `ar` an address range, `poi` a point of interest, `loc` a locality. Postal Addressing records are `pap` and `par`.
/// - `id` is the dataset, the kind, HERE's key and the language code. A range id carries a further segment holding the interpolated house number (`herewe_ar|74024700!27769096|8|de`).
/// - Text fields are empty strings, never null. Coordinates are empty strings when absent.
/// - Only `line_1` and `line_2` are ever populated. `line_1` is the building name line where the record has one, otherwise the street line. Ranges, points of interest and localities produce at most one line.
/// - Casing is as HERE ships it. Only the Postal Addressing fields are title cased.
/// - `language` is the ISO 639-1 code for the record. A street named in more than one language yields one record per language, identical but for the language segment of `id`.
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct HereAddress {
    /// Globally unique internally generated identifier for an address
    ///
    /// Always sent by the API.
    pub id: Option<String>,
    /// Three character country code based on ISO Standard 3166.
    ///
    /// Always sent by the API.
    pub country_iso: Option<String>,
    /// HERE regional dataset the address was sourced from.
    ///
    /// Sent values: `"herewe"`, `"heret"`, `"heresa"`, `"hereo"`, `"herena"`, `"heremeas"`, `"heremea"`, `"herem"`, `"herei"`, `"herehk"`, `"hereee"`, `"hereap"`.
    ///
    /// Always sent by the API.
    pub dataset: Option<super::Dataset>,
    /// ISO 639-1 language code of the record, mapped down from HERE's three-letter code. Taken from the address point, the road for a range, the point of interest or the administrative place for a locality.
    ///
    /// Always sent by the API.
    pub language: Option<String>,
    /// First address line.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub line_1: Option<String>,
    /// Second address line.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub line_2: Option<String>,
    /// Third address line. Always the empty string `""` for HERE records, which produce at most two lines.
    ///
    ///
    /// Always sent by the API.
    pub line_3: Option<String>,
    /// Fourth address line. Always the empty string `""` for HERE records, which produce at most two lines.
    ///
    ///
    /// Always sent by the API.
    pub line_4: Option<String>,
    /// Fifth address line. Always the empty string `""` for HERE records, which produce at most two lines.
    ///
    ///
    /// Always sent by the API.
    pub line_5: Option<String>,
    /// Address / House Number uniquely identifying the address along the specified road link.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub address: Option<String>,
    /// Always sent by the API.
    pub delivery_latitude: Option<crate::StringOrNumber>,
    /// Always sent by the API.
    pub delivery_longitude: Option<crate::StringOrNumber>,
    /// Name of the Building to which the Point Address is associated.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub building_name: Option<String>,
    /// Always sent by the API.
    pub latitude: Option<crate::StringOrNumber>,
    /// Always sent by the API.
    pub longitude: Option<crate::StringOrNumber>,
    /// The full spelling of the street name, including Prefix, Base Name, Suffix, Street Type, and Direction on Sign.
    ///
    /// Can be empty string `""` if not present.
    ///
    /// Always sent by the API.
    pub street_name: Option<String>,
    /// Full postal code; could be numeric or alphanumeric postal code.
    ///
    /// Can be empty string `""` if not present.
    ///
    /// Always sent by the API.
    pub postal_code: Option<String>,
    /// Identifies the highest administrative level in which a country can be subdivided.
    ///
    /// Can be empty string `""` if not present.
    ///
    /// Always sent by the API.
    pub order1_name: Option<String>,
    /// Identifies an intermediate administrative level of a country and is a sub-division of an Order-1 area. Only countries with a five (or more) level administrative hierarchy have Order-2 administrative levels defined. This feature can be used for destination selection and map display.
    ///
    /// Can be empty string `""` if not present.
    ///
    /// Always sent by the API.
    pub order2_name: Option<String>,
    /// Identifies the lowest level of the country's administrative hierarchy that is present country-wide. (No gaps exist in the coverage.)
    ///
    /// Can be empty string `""` if not present.
    ///
    /// Always sent by the API.
    pub order8_name: Option<String>,
    /// Identifies the lowest administrative level for a country. This level does not cover the entire country, (as opposed to the Order-8 Area level which does cover the entire country). This feature should be used in conjunction with Zone and Order-8 Area for destination selection. The Built-up Area polygon, as published in RDF_CARTO, can also be used for map display.
    ///
    /// Can be empty string `""` if not present.
    ///
    /// Always sent by the API.
    pub builtup_name: Option<String>,
    /// Name of the point of interest. Populated for point of interest records only.
    ///
    /// Can be empty string `""` if not present.
    ///
    /// Always sent by the API.
    pub poi_name: Option<String>,
    /// Name of the Building associated with a Micro Point Address.
    ///
    /// Can be empty string `""` if not present.
    ///
    /// Always sent by the API.
    pub building_unit_name: Option<String>,
    /// Name of floor or level within a building associated with a Micro Point Address.
    ///
    /// Can be empty string `""` if not present.
    ///
    /// Always sent by the API.
    pub level_name: Option<String>,
    /// Name of the unit (suite, etc) associated with a Micro Point Address.
    ///
    /// Can be empty string `""` if not present.
    ///
    /// Always sent by the API.
    pub unit_name: Option<String>,
    /// Additional address or building information.
    ///
    /// Can be empty string `""` if not present.
    ///
    /// Always sent by the API.
    pub suppl_address_info: Option<String>,
    /// Name of the group of buildings with which the address is associated.
    ///
    /// Can be empty string `""` if not present.
    ///
    /// Always sent by the API.
    pub building_grp_name: Option<String>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for HereAddress {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            id: crate::runtime::take(&mut m, "id"),
            country_iso: crate::runtime::take(&mut m, "country_iso"),
            dataset: crate::runtime::take(&mut m, "dataset"),
            language: crate::runtime::take(&mut m, "language"),
            line_1: crate::runtime::take(&mut m, "line_1"),
            line_2: crate::runtime::take(&mut m, "line_2"),
            line_3: crate::runtime::take(&mut m, "line_3"),
            line_4: crate::runtime::take(&mut m, "line_4"),
            line_5: crate::runtime::take(&mut m, "line_5"),
            address: crate::runtime::take(&mut m, "address"),
            delivery_latitude: crate::runtime::take(&mut m, "delivery_latitude"),
            delivery_longitude: crate::runtime::take(&mut m, "delivery_longitude"),
            building_name: crate::runtime::take(&mut m, "building_name"),
            latitude: crate::runtime::take(&mut m, "latitude"),
            longitude: crate::runtime::take(&mut m, "longitude"),
            street_name: crate::runtime::take(&mut m, "street_name"),
            postal_code: crate::runtime::take(&mut m, "postal_code"),
            order1_name: crate::runtime::take(&mut m, "order1_name"),
            order2_name: crate::runtime::take(&mut m, "order2_name"),
            order8_name: crate::runtime::take(&mut m, "order8_name"),
            builtup_name: crate::runtime::take(&mut m, "builtup_name"),
            poi_name: crate::runtime::take(&mut m, "poi_name"),
            building_unit_name: crate::runtime::take(&mut m, "building_unit_name"),
            level_name: crate::runtime::take(&mut m, "level_name"),
            unit_name: crate::runtime::take(&mut m, "unit_name"),
            suppl_address_info: crate::runtime::take(&mut m, "suppl_address_info"),
            building_grp_name: crate::runtime::take(&mut m, "building_grp_name"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "id", &self.id);
        crate::runtime::put(&mut m, "country_iso", &self.country_iso);
        crate::runtime::put(&mut m, "dataset", &self.dataset);
        crate::runtime::put(&mut m, "language", &self.language);
        crate::runtime::put(&mut m, "line_1", &self.line_1);
        crate::runtime::put(&mut m, "line_2", &self.line_2);
        crate::runtime::put(&mut m, "line_3", &self.line_3);
        crate::runtime::put(&mut m, "line_4", &self.line_4);
        crate::runtime::put(&mut m, "line_5", &self.line_5);
        crate::runtime::put(&mut m, "address", &self.address);
        crate::runtime::put(&mut m, "delivery_latitude", &self.delivery_latitude);
        crate::runtime::put(&mut m, "delivery_longitude", &self.delivery_longitude);
        crate::runtime::put(&mut m, "building_name", &self.building_name);
        crate::runtime::put(&mut m, "latitude", &self.latitude);
        crate::runtime::put(&mut m, "longitude", &self.longitude);
        crate::runtime::put(&mut m, "street_name", &self.street_name);
        crate::runtime::put(&mut m, "postal_code", &self.postal_code);
        crate::runtime::put(&mut m, "order1_name", &self.order1_name);
        crate::runtime::put(&mut m, "order2_name", &self.order2_name);
        crate::runtime::put(&mut m, "order8_name", &self.order8_name);
        crate::runtime::put(&mut m, "builtup_name", &self.builtup_name);
        crate::runtime::put(&mut m, "poi_name", &self.poi_name);
        crate::runtime::put(&mut m, "building_unit_name", &self.building_unit_name);
        crate::runtime::put(&mut m, "level_name", &self.level_name);
        crate::runtime::put(&mut m, "unit_name", &self.unit_name);
        crate::runtime::put(&mut m, "suppl_address_info", &self.suppl_address_info);
        crate::runtime::put(&mut m, "building_grp_name", &self.building_grp_name);
        m
    }
}

crate::runtime::object_serde!(HereAddress);
