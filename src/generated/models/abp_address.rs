// Generated from the OpenAPI spec. Do not edit.

/// A property record from Ordnance Survey's AddressBase Premium, Ordnance Survey's most detailed address dataset for Great Britain. Each record is a Basic Land and Property Unit (BLPU) keyed by its UPRN. Alongside the Royal Mail delivery point it carries the local authority address (`pao_*`, `sao_*`, `usrn`), classification (`classification_code`), lifecycle (`logical_status`, `blpu_state`), coordinates, Welsh alternatives (`welsh_*`), the street record (`street_*`) and cross references to OS MasterMap (`toid`), the Valuation Office Agency (`council_tax_ref`, `ndr_ref`) and ONS (`ons_ward_code`, `ons_parish_code`). Ordnance Survey publishes around 40 million records and refreshes them every six weeks.
///
/// How it differs from the neighbouring datasets:
///
/// - **AddressBase Core** (`ab`) is a weekly, flat cut of the current approved records: one row per UPRN with coordinates, a two-character classification and the key identifiers. It carries no history, no provisional records, no Welsh alternatives, no local authority address breakdown and no street, VOA or ONS cross references.
/// - **Royal Mail PAF** (`paf`) lists delivery points, keyed by UDPRN. The vast majority of PAF addresses are matched to a UPRN, but there will always be a small number (~1%) with no corresponding record on AddressBase Premium. PAF holds around 30 million GB delivery points against AddressBase Premium's 40 million UPRNs; the difference is non-postal objects (substations, car parks, sites under construction), provisional and historic records. Every GB PAF delivery point appears here as the `dpa_*` record.
/// - **OS NGD Address** carries the same content restructured into feature types with daily currency. AddressBase Premium is not being retired. The Ordnance Survey end of life notice for autumn 2027 covers AddressBase and AddressBase Plus only.
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct AbpAddress {
    /// Unique Property Reference Number - a persistent identifier for a Basic
    /// Land and Property Unit (BLPU). Up to 12 digits. Primary key for the
    /// BLPU spine. Carried as a string to preserve precision (12-digit values
    /// can exceed Number.MAX_SAFE_INTEGER).
    ///
    ///
    /// Always sent by the API.
    pub uprn: Option<String>,
    /// UPRN of the parent record where a parent-child relationship exists
    /// (flats sharing a building entrance, sub-units of a parent property).
    pub parent_uprn: Option<String>,
    /// Logical lifecycle status of the BLPU. `1` Approved, `6` Provisional,
    /// `8` Historical. BLPU records do not take value `3` (alternative).
    ///
    ///
    /// Always sent by the API.
    pub logical_status: Option<i64>,
    /// Physical state of the BLPU. `1` Under construction, `2` In use,
    /// `3` Unoccupied / vacant / derelict, `4` No longer existing,
    /// `6` Planning permission granted.
    pub blpu_state: Option<String>,
    /// Date the BLPU achieved its current state.
    pub blpu_state_date: Option<String>,
    /// Country containing the BLPU, determined by intersection with OS
    /// Boundary-Line. `E` England, `W` Wales, `S` Scotland, `N` Northern
    /// Ireland, `L` Channel Islands, `M` Isle of Man, `J` not assigned to a
    /// country.
    ///
    ///
    /// Always sent by the API.
    pub country: Option<String>,
    /// Latitude coordinate in the ETRS89 coordinate reference system.
    ///
    /// Always sent by the API.
    pub latitude: Option<f64>,
    /// Longitude coordinate in the ETRS89 coordinate reference system.
    ///
    /// Always sent by the API.
    pub longitude: Option<f64>,
    /// X location in metres on the OSGB36 British National Grid
    /// (precision 8, scale 2).
    ///
    ///
    /// Always sent by the API.
    pub x_coordinate: Option<f64>,
    /// Y location in metres on the OSGB36 British National Grid
    /// (precision 9, scale 2).
    ///
    ///
    /// Always sent by the API.
    pub y_coordinate: Option<f64>,
    /// Representative Point Code - reliability of the BLPU's coordinate, as
    /// assessed by the local authority custodian. `1` Central internal,
    /// `2` General internal, `3` Transitional, `4` Street location,
    /// `5` Postcode unit, `9` Low accuracy.
    pub rpc: Option<i64>,
    /// 4-digit identifier of the Local Authority responsible for maintaining
    /// the record.
    ///
    ///
    /// Always sent by the API.
    pub local_custodian_code: Option<i64>,
    /// Whether the address can receive mail per AddressBase rules. `D` linked
    /// to PAF, `N` not a postal address, `C` postal with a PAF-linked parent,
    /// `L` postal based on Local Authority information.
    ///
    ///
    /// Always sent by the API.
    pub addressbase_postal: Option<String>,
    /// Royal Mail PAF postcode, locally assigned by the custodian, or
    /// spatially derived where no PAF match exists. Up to 8 characters.
    ///
    ///
    /// Always sent by the API.
    pub postcode_locator: Option<String>,
    /// Count of child UPRNs for this record where parent-child relationships
    /// exist.
    ///
    ///
    /// Always sent by the API.
    pub multi_occ_count: Option<i64>,
    /// Date the address record was inserted into the database.
    pub blpu_start_date: Option<String>,
    /// Date the address record was closed in the database.
    pub blpu_end_date: Option<String>,
    /// Date of the most recent attribute change on the BLPU record.
    pub blpu_last_update_date: Option<String>,
    /// Date the record was inserted into the Local Authority database.
    pub blpu_entry_date: Option<String>,
    /// Royal Mail's Unique Delivery Point Reference Number - primary key for
    /// the Delivery Point Address (DPA) record. Up to 8 digits. NULL for
    /// non-postal UPRNs.
    pub udprn: Option<String>,
    /// Royal Mail-recognised organisation name from DPA, falling back to the
    /// AddressBase Organisation record's `organisation` when DPA is absent.
    /// Title-cased.
    pub organisation_name: Option<String>,
    /// Registered legal name from the AddressBase Organisation record.
    pub legal_name: Option<String>,
    /// Subdivision of an organisation that receives mail at a distinct
    /// delivery point. Requires `organisation_name` to be present.
    /// Title-cased.
    pub department_name: Option<String>,
    /// Property subdivision identifier (e.g. flat number). Requires
    /// `building_name` or `building_number`. Title-cased. Falls back to the
    /// LPI's `sao_text` when there is no delivery point.
    pub sub_building_name: Option<String>,
    /// Descriptive name applied to a single building or small group of
    /// buildings. Title-cased. Falls back to the LPI's SAO number/range plus
    /// `pao_text` when there is no delivery point.
    pub building_name: Option<String>,
    /// Numeric identifier for a single building or small group of buildings.
    /// Complex number formats (e.g. "12A") go in `building_name` or
    /// `sub_building_name`. Falls back to the LPI's `pao_start_number` when
    /// there is no delivery point and that number is a bare integer - a
    /// suffixed or ranged PAO number is folded onto `thoroughfare` instead.
    pub building_number: Option<i64>,
    /// Named thoroughfare within another named thoroughfare. Requires
    /// `thoroughfare` to be present. Title-cased.
    pub dependent_thoroughfare: Option<String>,
    /// Road, track or named access route with Royal Mail delivery points.
    /// Title-cased. Falls back to the LPI street's `street_description` (with a
    /// suffixed or ranged PAO number prefixed) when there is no delivery point.
    pub thoroughfare: Option<String>,
    /// Estate or area name used to distinguish similar thoroughfares within a
    /// dependent locality. Requires `dependent_locality`. Title-cased.
    pub double_dependent_locality: Option<String>,
    /// Subdivision of a post town to differentiate same-name thoroughfares.
    /// Title-cased. Falls back to the LPI street's `street_locality` when there
    /// is no delivery point.
    pub dependent_locality: Option<String>,
    /// Town or city of the Royal Mail sorting office serving this record.
    /// Capitalised. Falls back to the LPI street's `street_town` when there is
    /// no delivery point; NULL when neither is present.
    pub post_town: Option<String>,
    /// Royal Mail postcode from DPA, falling back to BLPU's `postcode_locator`
    /// when no Royal Mail delivery point exists. Uppercased, with single space
    /// between outward and inward portions.
    ///
    ///
    /// Always sent by the API.
    pub postcode: Option<String>,
    /// Royal Mail postal-user category. `S` Small user (e.g. a residential
    /// property), `L` Large user (e.g. a large commercial company).
    pub postcode_type: Option<String>,
    /// Two-character code uniquely identifying an individual delivery point
    /// within a postcode (Royal Mail DPS).
    pub delivery_point_suffix: Option<String>,
    /// Post Office Box number.
    pub po_box_number: Option<String>,
    /// Welsh translation of `dependent_thoroughfare`. Requires `welsh_thoroughfare`.
    pub welsh_dependent_thoroughfare: Option<String>,
    /// Welsh translation of `thoroughfare`.
    pub welsh_thoroughfare: Option<String>,
    /// Welsh translation of `double_dependent_locality`. Requires `welsh_dependent_locality`.
    pub welsh_double_dependent_locality: Option<String>,
    /// Welsh translation of `dependent_locality`.
    pub welsh_dependent_locality: Option<String>,
    /// Welsh translation of `post_town`.
    pub welsh_post_town: Option<String>,
    /// Date the PAF record was processed into the database.
    pub dpa_process_date: Option<String>,
    /// Date the address record was matched to the Delivery Point Address.
    pub dpa_start_date: Option<String>,
    /// Date the PAF record no longer existed in the database.
    pub dpa_end_date: Option<String>,
    /// Date any attribute on the DPA record was last changed.
    pub dpa_last_update_date: Option<String>,
    /// Date the PAF record was first loaded by GeoPlace.
    pub dpa_entry_date: Option<String>,
    /// Current AddressBase classification code, passed through verbatim at
    /// whatever level the custodian recorded. Usually tertiary (e.g. `RD03`
    /// semi-detached, `RD04` terraced, `RD06` self-contained flat, `CR01`
    /// retail), but can be quaternary (`LP03PA`), secondary (`RD`) or primary
    /// (`C`). Match on prefix rather than equality. Top-level categories: `R` Residential,
    /// `C` Commercial, `L` Land, `M` Military, `O` Other, `P` Parent shell,
    /// `U` Unclassified, `X` Dual use, `Z` Object of interest. NULL when no
    /// current classification row exists for the UPRN.
    pub classification_code: Option<String>,
    /// Name of the classification scheme applied to this record.
    pub class_scheme: Option<String>,
    /// Version number of the classification scheme in use (e.g. `1.0`).
    pub scheme_version: Option<f64>,
    /// Date the classification record was first loaded into the database.
    pub classification_start_date: Option<String>,
    /// Date the classification record ceased to exist.
    pub classification_end_date: Option<String>,
    /// Date of the most recent attribute change on the classification record.
    pub classification_last_update_date: Option<String>,
    /// Date the associated address record was inserted into the Local
    /// Authority database.
    pub classification_entry_date: Option<String>,
    /// Date the organisation record was initially loaded into the database.
    pub organisation_start_date: Option<String>,
    /// Date the organisation record ceased to exist.
    pub organisation_end_date: Option<String>,
    /// Date of the most recent attribute change on the organisation record.
    pub organisation_last_update_date: Option<String>,
    /// Date the UPRN was entered into the Local Authority database.
    pub organisation_entry_date: Option<String>,
    /// Unique identifier and primary key for the LPI record.
    pub lpi_key: Option<String>,
    /// Language used for this LPI record. `ENG` English, `CYM` Welsh,
    /// `GAE` Gaelic (Scottish), `BIL` Bilingual.
    pub lpi_language: Option<String>,
    /// Logical status of the LPI record. `1` Approved, `3` Alternative,
    /// `6` Provisional, `8` Historical.
    pub lpi_logical_status: Option<i64>,
    /// Date the LPI was first loaded into the database.
    pub lpi_start_date: Option<String>,
    /// Date the LPI record ceased to exist.
    pub lpi_end_date: Option<String>,
    /// Date of the most recent attribute change on the LPI record.
    pub lpi_last_update_date: Option<String>,
    /// Date the LPI record was inserted into the Local Authority database.
    pub lpi_entry_date: Option<String>,
    /// Number of the Secondary Addressable Object, or range start. Requires
    /// `pao_start_number` or `pao_text` to be present.
    pub sao_start_number: Option<i64>,
    /// Suffix appended to `sao_start_number`. Requires `sao_start_number`.
    pub sao_start_suffix: Option<String>,
    /// End number of the SAO range. Requires `sao_start_number`.
    pub sao_end_number: Option<i64>,
    /// Suffix appended to `sao_end_number`. Requires `sao_end_number`.
    pub sao_end_suffix: Option<String>,
    /// Building name or description for the Secondary Addressable Object
    /// (e.g. "FLAT 1", "UNIT B"). Requires `pao_start_number` or `pao_text`.
    pub sao_text: Option<String>,
    /// Number of the Primary Addressable Object, or range start. Mandatory if
    /// `pao_text` is absent.
    pub pao_start_number: Option<i64>,
    /// Suffix appended to `pao_start_number`. Requires `pao_start_number`.
    pub pao_start_suffix: Option<String>,
    /// End number of the PAO range. Requires `pao_start_number`.
    pub pao_end_number: Option<i64>,
    /// Suffix appended to `pao_end_number`. Requires `pao_end_number`.
    pub pao_end_suffix: Option<String>,
    /// Building name or description for the Primary Addressable Object.
    /// Mandatory if `pao_start_number` is absent.
    pub pao_text: Option<String>,
    /// Unique Street Reference Number linking this LPI to its Street record.
    /// Up to 8 digits.
    pub usrn: Option<String>,
    /// Confidence of the LPI to Street linkage. `1` Matched manually to the
    /// nearest accessible Street, `2` Matched spatially to the nearest USRN.
    pub usrn_match_indicator: Option<String>,
    /// Third-level geographic area name such as island or property group.
    pub area_name: Option<String>,
    /// Vertical position of the property (e.g. "GROUND FLOOR").
    pub level: Option<String>,
    /// Whether the LPI corresponds to an entry in the official Street Name and
    /// Numbering register. `Y` Official address, `N` Unofficial address.
    pub official_flag: Option<String>,
    /// Description of the street record type. `1` Official designated Street
    /// Name, `2` Street Description, `3` Numbered Street, `4` Unofficial
    /// Street Description, `9` Description used for LLPG Access.
    pub street_record_type: Option<i64>,
    /// Code identifying the Street Naming and Numbering Authority or Local
    /// Highway Authority (DfT-allocated).
    pub swa_org_ref_naming: Option<i64>,
    /// Current state of the street. `1` Under construction, `2` Open,
    /// `4` Permanently closed.
    pub street_state: Option<String>,
    /// Date when the street achieved its current state.
    pub street_state_date: Option<String>,
    /// Surface finish of the street. `1` Metalled, `2` Unmetalled, `3` Mixed.
    pub street_surface: Option<String>,
    /// Primary classification of the street record. `4` Pedestrian way or
    /// footpath, `6` Cycletrack or cycleway, `8` All vehicles, `9` Restricted
    /// byway, `10` Bridleway.
    pub street_classification: Option<String>,
    /// Date this street record or version was inserted into the database.
    pub street_start_date: Option<String>,
    /// Date when any attribute of the street record was last changed.
    pub street_last_update_date: Option<String>,
    /// Date the street record was entered into the Local Authority database.
    pub street_record_entry_date: Option<String>,
    /// X coordinate (BNG) for the street start point.
    pub street_start_x: Option<f64>,
    /// Y coordinate (BNG) for the street start point.
    pub street_start_y: Option<f64>,
    /// Latitude (ETRS89) for the street start point.
    pub street_start_lat: Option<f64>,
    /// Longitude (ETRS89) for the street start point.
    pub street_start_long: Option<f64>,
    /// X coordinate (BNG) for the street end point.
    pub street_end_x: Option<f64>,
    /// Y coordinate (BNG) for the street end point.
    pub street_end_y: Option<f64>,
    /// Latitude (ETRS89) for the street end point.
    pub street_end_lat: Option<f64>,
    /// Longitude (ETRS89) for the street end point.
    pub street_end_long: Option<f64>,
    /// Accuracy of street-coordinate data capture, in metres.
    pub street_tolerance: Option<i64>,
    /// Street name, description or street number.
    pub street_description: Option<String>,
    /// Geographical area within a town.
    pub street_locality: Option<String>,
    /// Name of the town. Required for Street Record Types `1` and `2`;
    /// optional for types `3`, `4` and `9`.
    pub street_town: Option<String>,
    /// Local Highway Authority name (administrative area / county / unitary
    /// authority). Field name spelling preserved verbatim from OS
    /// (`ADMINSTRATIVE_AREA`).
    pub adminstrative_area: Option<String>,
    /// Language of the street descriptor. `ENG` English, `CYM` Welsh,
    /// `GAE` Gaelic (Scottish), `BIL` Bilingual.
    pub sd_language: Option<String>,
    /// Date the street descriptor record was first created in the database.
    pub sd_start_date: Option<String>,
    /// Date the street descriptor record ceased to exist.
    pub sd_end_date: Option<String>,
    /// Date of the most recent attribute change on the street descriptor record.
    pub sd_last_update_date: Option<String>,
    /// Date the street descriptor record was entered into the Local Authority
    /// database.
    pub sd_entry_date: Option<String>,
    /// OS MasterMap Topography Layer TOID (cross-reference source `7666MT`)
    /// linked to the UPRN.
    pub toid: Option<String>,
    /// OS MasterMap Address Layer 2 TOID (cross-reference source `7666MA`)
    /// linked to the UPRN.
    pub toid_address: Option<String>,
    /// OS MasterMap Highways TOID (cross-reference source `7666MI`) linked to
    /// the UPRN.
    pub toid_highways: Option<String>,
    /// Centrally created Valuation Office Agency council tax reference
    /// (cross-reference source `7666VC`) linked to the UPRN.
    pub council_tax_ref: Option<String>,
    /// Centrally created Valuation Office Agency non-domestic rates reference
    /// (cross-reference source `7666VN`) linked to the UPRN.
    pub ndr_ref: Option<String>,
    /// Office for National Statistics ward code (cross-reference source
    /// `7666OW`) linked to the UPRN.
    pub ons_ward_code: Option<String>,
    /// Office for National Statistics parish code (cross-reference source
    /// `7666OP`) linked to the UPRN.
    pub ons_parish_code: Option<String>,
    /// Stable identifier for the record, `abp_` prefixed to the UPRN. Accepted
    /// by the resolve endpoints.
    ///
    ///
    /// Always sent by the API.
    pub id: Option<String>,
    /// Dataset this record belongs to.
    ///
    /// Always sent by the API.
    pub dataset: Option<String>,
    /// ISO 3166-1 alpha-3 code for the country covered by the dataset. Always
    /// `GBR` - use `country` for the England / Wales / Scotland split.
    ///
    ///
    /// Always sent by the API.
    pub country_iso: Option<String>,
    /// Single-line address used for autocomplete suggestions: the address line
    /// components, then the post town, then the outward half of the postcode,
    /// comma separated. Repeated components are collapsed.
    ///
    ///
    /// Always sent by the API.
    pub suggestion_line: Option<String>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for AbpAddress {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            uprn: crate::runtime::take(&mut m, "uprn"),
            parent_uprn: crate::runtime::take(&mut m, "parent_uprn"),
            logical_status: crate::runtime::take(&mut m, "logical_status"),
            blpu_state: crate::runtime::take(&mut m, "blpu_state"),
            blpu_state_date: crate::runtime::take(&mut m, "blpu_state_date"),
            country: crate::runtime::take(&mut m, "country"),
            latitude: crate::runtime::take(&mut m, "latitude"),
            longitude: crate::runtime::take(&mut m, "longitude"),
            x_coordinate: crate::runtime::take(&mut m, "x_coordinate"),
            y_coordinate: crate::runtime::take(&mut m, "y_coordinate"),
            rpc: crate::runtime::take(&mut m, "rpc"),
            local_custodian_code: crate::runtime::take(&mut m, "local_custodian_code"),
            addressbase_postal: crate::runtime::take(&mut m, "addressbase_postal"),
            postcode_locator: crate::runtime::take(&mut m, "postcode_locator"),
            multi_occ_count: crate::runtime::take(&mut m, "multi_occ_count"),
            blpu_start_date: crate::runtime::take(&mut m, "blpu_start_date"),
            blpu_end_date: crate::runtime::take(&mut m, "blpu_end_date"),
            blpu_last_update_date: crate::runtime::take(&mut m, "blpu_last_update_date"),
            blpu_entry_date: crate::runtime::take(&mut m, "blpu_entry_date"),
            udprn: crate::runtime::take(&mut m, "udprn"),
            organisation_name: crate::runtime::take(&mut m, "organisation_name"),
            legal_name: crate::runtime::take(&mut m, "legal_name"),
            department_name: crate::runtime::take(&mut m, "department_name"),
            sub_building_name: crate::runtime::take(&mut m, "sub_building_name"),
            building_name: crate::runtime::take(&mut m, "building_name"),
            building_number: crate::runtime::take(&mut m, "building_number"),
            dependent_thoroughfare: crate::runtime::take(&mut m, "dependent_thoroughfare"),
            thoroughfare: crate::runtime::take(&mut m, "thoroughfare"),
            double_dependent_locality: crate::runtime::take(&mut m, "double_dependent_locality"),
            dependent_locality: crate::runtime::take(&mut m, "dependent_locality"),
            post_town: crate::runtime::take(&mut m, "post_town"),
            postcode: crate::runtime::take(&mut m, "postcode"),
            postcode_type: crate::runtime::take(&mut m, "postcode_type"),
            delivery_point_suffix: crate::runtime::take(&mut m, "delivery_point_suffix"),
            po_box_number: crate::runtime::take(&mut m, "po_box_number"),
            welsh_dependent_thoroughfare: crate::runtime::take(
                &mut m,
                "welsh_dependent_thoroughfare",
            ),
            welsh_thoroughfare: crate::runtime::take(&mut m, "welsh_thoroughfare"),
            welsh_double_dependent_locality: crate::runtime::take(
                &mut m,
                "welsh_double_dependent_locality",
            ),
            welsh_dependent_locality: crate::runtime::take(&mut m, "welsh_dependent_locality"),
            welsh_post_town: crate::runtime::take(&mut m, "welsh_post_town"),
            dpa_process_date: crate::runtime::take(&mut m, "dpa_process_date"),
            dpa_start_date: crate::runtime::take(&mut m, "dpa_start_date"),
            dpa_end_date: crate::runtime::take(&mut m, "dpa_end_date"),
            dpa_last_update_date: crate::runtime::take(&mut m, "dpa_last_update_date"),
            dpa_entry_date: crate::runtime::take(&mut m, "dpa_entry_date"),
            classification_code: crate::runtime::take(&mut m, "classification_code"),
            class_scheme: crate::runtime::take(&mut m, "class_scheme"),
            scheme_version: crate::runtime::take(&mut m, "scheme_version"),
            classification_start_date: crate::runtime::take(&mut m, "classification_start_date"),
            classification_end_date: crate::runtime::take(&mut m, "classification_end_date"),
            classification_last_update_date: crate::runtime::take(
                &mut m,
                "classification_last_update_date",
            ),
            classification_entry_date: crate::runtime::take(&mut m, "classification_entry_date"),
            organisation_start_date: crate::runtime::take(&mut m, "organisation_start_date"),
            organisation_end_date: crate::runtime::take(&mut m, "organisation_end_date"),
            organisation_last_update_date: crate::runtime::take(
                &mut m,
                "organisation_last_update_date",
            ),
            organisation_entry_date: crate::runtime::take(&mut m, "organisation_entry_date"),
            lpi_key: crate::runtime::take(&mut m, "lpi_key"),
            lpi_language: crate::runtime::take(&mut m, "lpi_language"),
            lpi_logical_status: crate::runtime::take(&mut m, "lpi_logical_status"),
            lpi_start_date: crate::runtime::take(&mut m, "lpi_start_date"),
            lpi_end_date: crate::runtime::take(&mut m, "lpi_end_date"),
            lpi_last_update_date: crate::runtime::take(&mut m, "lpi_last_update_date"),
            lpi_entry_date: crate::runtime::take(&mut m, "lpi_entry_date"),
            sao_start_number: crate::runtime::take(&mut m, "sao_start_number"),
            sao_start_suffix: crate::runtime::take(&mut m, "sao_start_suffix"),
            sao_end_number: crate::runtime::take(&mut m, "sao_end_number"),
            sao_end_suffix: crate::runtime::take(&mut m, "sao_end_suffix"),
            sao_text: crate::runtime::take(&mut m, "sao_text"),
            pao_start_number: crate::runtime::take(&mut m, "pao_start_number"),
            pao_start_suffix: crate::runtime::take(&mut m, "pao_start_suffix"),
            pao_end_number: crate::runtime::take(&mut m, "pao_end_number"),
            pao_end_suffix: crate::runtime::take(&mut m, "pao_end_suffix"),
            pao_text: crate::runtime::take(&mut m, "pao_text"),
            usrn: crate::runtime::take(&mut m, "usrn"),
            usrn_match_indicator: crate::runtime::take(&mut m, "usrn_match_indicator"),
            area_name: crate::runtime::take(&mut m, "area_name"),
            level: crate::runtime::take(&mut m, "level"),
            official_flag: crate::runtime::take(&mut m, "official_flag"),
            street_record_type: crate::runtime::take(&mut m, "street_record_type"),
            swa_org_ref_naming: crate::runtime::take(&mut m, "swa_org_ref_naming"),
            street_state: crate::runtime::take(&mut m, "street_state"),
            street_state_date: crate::runtime::take(&mut m, "street_state_date"),
            street_surface: crate::runtime::take(&mut m, "street_surface"),
            street_classification: crate::runtime::take(&mut m, "street_classification"),
            street_start_date: crate::runtime::take(&mut m, "street_start_date"),
            street_last_update_date: crate::runtime::take(&mut m, "street_last_update_date"),
            street_record_entry_date: crate::runtime::take(&mut m, "street_record_entry_date"),
            street_start_x: crate::runtime::take(&mut m, "street_start_x"),
            street_start_y: crate::runtime::take(&mut m, "street_start_y"),
            street_start_lat: crate::runtime::take(&mut m, "street_start_lat"),
            street_start_long: crate::runtime::take(&mut m, "street_start_long"),
            street_end_x: crate::runtime::take(&mut m, "street_end_x"),
            street_end_y: crate::runtime::take(&mut m, "street_end_y"),
            street_end_lat: crate::runtime::take(&mut m, "street_end_lat"),
            street_end_long: crate::runtime::take(&mut m, "street_end_long"),
            street_tolerance: crate::runtime::take(&mut m, "street_tolerance"),
            street_description: crate::runtime::take(&mut m, "street_description"),
            street_locality: crate::runtime::take(&mut m, "street_locality"),
            street_town: crate::runtime::take(&mut m, "street_town"),
            adminstrative_area: crate::runtime::take(&mut m, "adminstrative_area"),
            sd_language: crate::runtime::take(&mut m, "sd_language"),
            sd_start_date: crate::runtime::take(&mut m, "sd_start_date"),
            sd_end_date: crate::runtime::take(&mut m, "sd_end_date"),
            sd_last_update_date: crate::runtime::take(&mut m, "sd_last_update_date"),
            sd_entry_date: crate::runtime::take(&mut m, "sd_entry_date"),
            toid: crate::runtime::take(&mut m, "toid"),
            toid_address: crate::runtime::take(&mut m, "toid_address"),
            toid_highways: crate::runtime::take(&mut m, "toid_highways"),
            council_tax_ref: crate::runtime::take(&mut m, "council_tax_ref"),
            ndr_ref: crate::runtime::take(&mut m, "ndr_ref"),
            ons_ward_code: crate::runtime::take(&mut m, "ons_ward_code"),
            ons_parish_code: crate::runtime::take(&mut m, "ons_parish_code"),
            id: crate::runtime::take(&mut m, "id"),
            dataset: crate::runtime::take(&mut m, "dataset"),
            country_iso: crate::runtime::take(&mut m, "country_iso"),
            suggestion_line: crate::runtime::take(&mut m, "suggestion_line"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "uprn", &self.uprn);
        crate::runtime::put(&mut m, "parent_uprn", &self.parent_uprn);
        crate::runtime::put(&mut m, "logical_status", &self.logical_status);
        crate::runtime::put(&mut m, "blpu_state", &self.blpu_state);
        crate::runtime::put(&mut m, "blpu_state_date", &self.blpu_state_date);
        crate::runtime::put(&mut m, "country", &self.country);
        crate::runtime::put(&mut m, "latitude", &self.latitude);
        crate::runtime::put(&mut m, "longitude", &self.longitude);
        crate::runtime::put(&mut m, "x_coordinate", &self.x_coordinate);
        crate::runtime::put(&mut m, "y_coordinate", &self.y_coordinate);
        crate::runtime::put(&mut m, "rpc", &self.rpc);
        crate::runtime::put(&mut m, "local_custodian_code", &self.local_custodian_code);
        crate::runtime::put(&mut m, "addressbase_postal", &self.addressbase_postal);
        crate::runtime::put(&mut m, "postcode_locator", &self.postcode_locator);
        crate::runtime::put(&mut m, "multi_occ_count", &self.multi_occ_count);
        crate::runtime::put(&mut m, "blpu_start_date", &self.blpu_start_date);
        crate::runtime::put(&mut m, "blpu_end_date", &self.blpu_end_date);
        crate::runtime::put(&mut m, "blpu_last_update_date", &self.blpu_last_update_date);
        crate::runtime::put(&mut m, "blpu_entry_date", &self.blpu_entry_date);
        crate::runtime::put(&mut m, "udprn", &self.udprn);
        crate::runtime::put(&mut m, "organisation_name", &self.organisation_name);
        crate::runtime::put(&mut m, "legal_name", &self.legal_name);
        crate::runtime::put(&mut m, "department_name", &self.department_name);
        crate::runtime::put(&mut m, "sub_building_name", &self.sub_building_name);
        crate::runtime::put(&mut m, "building_name", &self.building_name);
        crate::runtime::put(&mut m, "building_number", &self.building_number);
        crate::runtime::put(
            &mut m,
            "dependent_thoroughfare",
            &self.dependent_thoroughfare,
        );
        crate::runtime::put(&mut m, "thoroughfare", &self.thoroughfare);
        crate::runtime::put(
            &mut m,
            "double_dependent_locality",
            &self.double_dependent_locality,
        );
        crate::runtime::put(&mut m, "dependent_locality", &self.dependent_locality);
        crate::runtime::put(&mut m, "post_town", &self.post_town);
        crate::runtime::put(&mut m, "postcode", &self.postcode);
        crate::runtime::put(&mut m, "postcode_type", &self.postcode_type);
        crate::runtime::put(&mut m, "delivery_point_suffix", &self.delivery_point_suffix);
        crate::runtime::put(&mut m, "po_box_number", &self.po_box_number);
        crate::runtime::put(
            &mut m,
            "welsh_dependent_thoroughfare",
            &self.welsh_dependent_thoroughfare,
        );
        crate::runtime::put(&mut m, "welsh_thoroughfare", &self.welsh_thoroughfare);
        crate::runtime::put(
            &mut m,
            "welsh_double_dependent_locality",
            &self.welsh_double_dependent_locality,
        );
        crate::runtime::put(
            &mut m,
            "welsh_dependent_locality",
            &self.welsh_dependent_locality,
        );
        crate::runtime::put(&mut m, "welsh_post_town", &self.welsh_post_town);
        crate::runtime::put(&mut m, "dpa_process_date", &self.dpa_process_date);
        crate::runtime::put(&mut m, "dpa_start_date", &self.dpa_start_date);
        crate::runtime::put(&mut m, "dpa_end_date", &self.dpa_end_date);
        crate::runtime::put(&mut m, "dpa_last_update_date", &self.dpa_last_update_date);
        crate::runtime::put(&mut m, "dpa_entry_date", &self.dpa_entry_date);
        crate::runtime::put(&mut m, "classification_code", &self.classification_code);
        crate::runtime::put(&mut m, "class_scheme", &self.class_scheme);
        crate::runtime::put(&mut m, "scheme_version", &self.scheme_version);
        crate::runtime::put(
            &mut m,
            "classification_start_date",
            &self.classification_start_date,
        );
        crate::runtime::put(
            &mut m,
            "classification_end_date",
            &self.classification_end_date,
        );
        crate::runtime::put(
            &mut m,
            "classification_last_update_date",
            &self.classification_last_update_date,
        );
        crate::runtime::put(
            &mut m,
            "classification_entry_date",
            &self.classification_entry_date,
        );
        crate::runtime::put(
            &mut m,
            "organisation_start_date",
            &self.organisation_start_date,
        );
        crate::runtime::put(&mut m, "organisation_end_date", &self.organisation_end_date);
        crate::runtime::put(
            &mut m,
            "organisation_last_update_date",
            &self.organisation_last_update_date,
        );
        crate::runtime::put(
            &mut m,
            "organisation_entry_date",
            &self.organisation_entry_date,
        );
        crate::runtime::put(&mut m, "lpi_key", &self.lpi_key);
        crate::runtime::put(&mut m, "lpi_language", &self.lpi_language);
        crate::runtime::put(&mut m, "lpi_logical_status", &self.lpi_logical_status);
        crate::runtime::put(&mut m, "lpi_start_date", &self.lpi_start_date);
        crate::runtime::put(&mut m, "lpi_end_date", &self.lpi_end_date);
        crate::runtime::put(&mut m, "lpi_last_update_date", &self.lpi_last_update_date);
        crate::runtime::put(&mut m, "lpi_entry_date", &self.lpi_entry_date);
        crate::runtime::put(&mut m, "sao_start_number", &self.sao_start_number);
        crate::runtime::put(&mut m, "sao_start_suffix", &self.sao_start_suffix);
        crate::runtime::put(&mut m, "sao_end_number", &self.sao_end_number);
        crate::runtime::put(&mut m, "sao_end_suffix", &self.sao_end_suffix);
        crate::runtime::put(&mut m, "sao_text", &self.sao_text);
        crate::runtime::put(&mut m, "pao_start_number", &self.pao_start_number);
        crate::runtime::put(&mut m, "pao_start_suffix", &self.pao_start_suffix);
        crate::runtime::put(&mut m, "pao_end_number", &self.pao_end_number);
        crate::runtime::put(&mut m, "pao_end_suffix", &self.pao_end_suffix);
        crate::runtime::put(&mut m, "pao_text", &self.pao_text);
        crate::runtime::put(&mut m, "usrn", &self.usrn);
        crate::runtime::put(&mut m, "usrn_match_indicator", &self.usrn_match_indicator);
        crate::runtime::put(&mut m, "area_name", &self.area_name);
        crate::runtime::put(&mut m, "level", &self.level);
        crate::runtime::put(&mut m, "official_flag", &self.official_flag);
        crate::runtime::put(&mut m, "street_record_type", &self.street_record_type);
        crate::runtime::put(&mut m, "swa_org_ref_naming", &self.swa_org_ref_naming);
        crate::runtime::put(&mut m, "street_state", &self.street_state);
        crate::runtime::put(&mut m, "street_state_date", &self.street_state_date);
        crate::runtime::put(&mut m, "street_surface", &self.street_surface);
        crate::runtime::put(&mut m, "street_classification", &self.street_classification);
        crate::runtime::put(&mut m, "street_start_date", &self.street_start_date);
        crate::runtime::put(
            &mut m,
            "street_last_update_date",
            &self.street_last_update_date,
        );
        crate::runtime::put(
            &mut m,
            "street_record_entry_date",
            &self.street_record_entry_date,
        );
        crate::runtime::put(&mut m, "street_start_x", &self.street_start_x);
        crate::runtime::put(&mut m, "street_start_y", &self.street_start_y);
        crate::runtime::put(&mut m, "street_start_lat", &self.street_start_lat);
        crate::runtime::put(&mut m, "street_start_long", &self.street_start_long);
        crate::runtime::put(&mut m, "street_end_x", &self.street_end_x);
        crate::runtime::put(&mut m, "street_end_y", &self.street_end_y);
        crate::runtime::put(&mut m, "street_end_lat", &self.street_end_lat);
        crate::runtime::put(&mut m, "street_end_long", &self.street_end_long);
        crate::runtime::put(&mut m, "street_tolerance", &self.street_tolerance);
        crate::runtime::put(&mut m, "street_description", &self.street_description);
        crate::runtime::put(&mut m, "street_locality", &self.street_locality);
        crate::runtime::put(&mut m, "street_town", &self.street_town);
        crate::runtime::put(&mut m, "adminstrative_area", &self.adminstrative_area);
        crate::runtime::put(&mut m, "sd_language", &self.sd_language);
        crate::runtime::put(&mut m, "sd_start_date", &self.sd_start_date);
        crate::runtime::put(&mut m, "sd_end_date", &self.sd_end_date);
        crate::runtime::put(&mut m, "sd_last_update_date", &self.sd_last_update_date);
        crate::runtime::put(&mut m, "sd_entry_date", &self.sd_entry_date);
        crate::runtime::put(&mut m, "toid", &self.toid);
        crate::runtime::put(&mut m, "toid_address", &self.toid_address);
        crate::runtime::put(&mut m, "toid_highways", &self.toid_highways);
        crate::runtime::put(&mut m, "council_tax_ref", &self.council_tax_ref);
        crate::runtime::put(&mut m, "ndr_ref", &self.ndr_ref);
        crate::runtime::put(&mut m, "ons_ward_code", &self.ons_ward_code);
        crate::runtime::put(&mut m, "ons_parish_code", &self.ons_parish_code);
        crate::runtime::put(&mut m, "id", &self.id);
        crate::runtime::put(&mut m, "dataset", &self.dataset);
        crate::runtime::put(&mut m, "country_iso", &self.country_iso);
        crate::runtime::put(&mut m, "suggestion_line", &self.suggestion_line);
        m
    }
}

crate::runtime::object_serde!(AbpAddress);
