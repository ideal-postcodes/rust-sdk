// Generated from the OpenAPI spec. Do not edit.

/// The Royal Mail PAF record backing a `pafa` address, with the alias applied. Alias data holds alternative address details the public uses when addressing mail, which are not required for delivery.
///
/// This is the parent delivery point, not the alias row: the alias text replaces the building name, organisation name or department name, so those three fields carry the alias and the rest is the parent PAF record. The alias row's own columns (`alias_text`, `category`, `currency`) are not yet returned. `id` is the parent UDPRN plus a hash of the alias text, since a delivery point can carry several aliases.
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct PafaAddress {
    /// Always sent by the API.
    pub dataset: Option<String>,
    /// Postcode, space separated
    ///
    /// Always sent by the API.
    pub postcode: Option<String>,
    /// Royal Mail post town, title cased
    ///
    /// Always sent by the API.
    pub post_town: Option<String>,
    /// Dependant locality. Empty string when not present
    ///
    /// Always sent by the API.
    pub dependant_locality: Option<String>,
    /// Double dependant locality. Empty string when not present
    ///
    /// Always sent by the API.
    pub double_dependant_locality: Option<String>,
    /// Street name
    ///
    /// Always sent by the API.
    pub thoroughfare: Option<String>,
    /// Dependant street name. Empty string when not present
    ///
    /// Always sent by the API.
    pub dependant_thoroughfare: Option<String>,
    /// Building number. Empty string when not present, or when PAF merges it into the building name
    ///
    /// Always sent by the API.
    pub building_number: Option<String>,
    /// Building name. Empty string when not present
    ///
    /// Always sent by the API.
    pub building_name: Option<String>,
    /// Sub building name. Empty string when not present
    ///
    /// Always sent by the API.
    pub sub_building_name: Option<String>,
    /// Department name within an organisation. Empty string when not present
    ///
    /// Always sent by the API.
    pub department_name: Option<String>,
    /// Organisation name. Empty string when not present
    ///
    /// Always sent by the API.
    pub organisation_name: Option<String>,
    /// Unique Delivery Point Reference Number
    ///
    /// Always sent by the API.
    pub udprn: Option<i64>,
    /// Postcode type.
    ///
    ///   - `S` Small user
    ///   - `L` Large user
    ///   - `""` where Royal Mail supplies none
    ///
    ///
    /// Always sent by the API.
    pub postcode_type: Option<super::PostcodeType>,
    /// Small user organisation indicator. `Y` where the small user postcode is held by an organisation
    ///
    /// Always sent by the API.
    pub su_organisation_indicator: Option<String>,
    /// Royal Mail delivery point suffix
    ///
    /// Always sent by the API.
    pub delivery_point_suffix: Option<String>,
    /// PO Box number. Empty string when not present
    ///
    /// Always sent by the API.
    pub po_box: Option<String>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for PafaAddress {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            dataset: crate::runtime::take(&mut m, "dataset"),
            postcode: crate::runtime::take(&mut m, "postcode"),
            post_town: crate::runtime::take(&mut m, "post_town"),
            dependant_locality: crate::runtime::take(&mut m, "dependant_locality"),
            double_dependant_locality: crate::runtime::take(&mut m, "double_dependant_locality"),
            thoroughfare: crate::runtime::take(&mut m, "thoroughfare"),
            dependant_thoroughfare: crate::runtime::take(&mut m, "dependant_thoroughfare"),
            building_number: crate::runtime::take(&mut m, "building_number"),
            building_name: crate::runtime::take(&mut m, "building_name"),
            sub_building_name: crate::runtime::take(&mut m, "sub_building_name"),
            department_name: crate::runtime::take(&mut m, "department_name"),
            organisation_name: crate::runtime::take(&mut m, "organisation_name"),
            udprn: crate::runtime::take(&mut m, "udprn"),
            postcode_type: crate::runtime::take(&mut m, "postcode_type"),
            su_organisation_indicator: crate::runtime::take(&mut m, "su_organisation_indicator"),
            delivery_point_suffix: crate::runtime::take(&mut m, "delivery_point_suffix"),
            po_box: crate::runtime::take(&mut m, "po_box"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "dataset", &self.dataset);
        crate::runtime::put(&mut m, "postcode", &self.postcode);
        crate::runtime::put(&mut m, "post_town", &self.post_town);
        crate::runtime::put(&mut m, "dependant_locality", &self.dependant_locality);
        crate::runtime::put(
            &mut m,
            "double_dependant_locality",
            &self.double_dependant_locality,
        );
        crate::runtime::put(&mut m, "thoroughfare", &self.thoroughfare);
        crate::runtime::put(
            &mut m,
            "dependant_thoroughfare",
            &self.dependant_thoroughfare,
        );
        crate::runtime::put(&mut m, "building_number", &self.building_number);
        crate::runtime::put(&mut m, "building_name", &self.building_name);
        crate::runtime::put(&mut m, "sub_building_name", &self.sub_building_name);
        crate::runtime::put(&mut m, "department_name", &self.department_name);
        crate::runtime::put(&mut m, "organisation_name", &self.organisation_name);
        crate::runtime::put(&mut m, "udprn", &self.udprn);
        crate::runtime::put(&mut m, "postcode_type", &self.postcode_type);
        crate::runtime::put(
            &mut m,
            "su_organisation_indicator",
            &self.su_organisation_indicator,
        );
        crate::runtime::put(&mut m, "delivery_point_suffix", &self.delivery_point_suffix);
        crate::runtime::put(&mut m, "po_box", &self.po_box);
        m
    }
}

crate::runtime::object_serde!(PafaAddress);
