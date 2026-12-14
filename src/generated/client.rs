// Generated from the OpenAPI spec. Do not edit.

impl crate::runtime::Client {
    /// Lookup Postcode
    ///
    /// Returns the complete list of addresses for a postcode. Postcode searches are space and case insensitive.
    ///
    /// Each request looks up one postcode. To extract the addresses for several postcodes, send one request per postcode.
    ///
    /// Use it to power postcode-driven address searches, like [Postcode Lookup](https://docs.ideal-postcodes.co.uk/docs/postcode-lookup).
    ///
    /// Postcode lookup covers the United Kingdom, the Republic of Ireland, the Netherlands and Singapore. The API detects the format of the postcode you submit. UK and Irish postcodes are searched by default. For a Dutch or Singapore postcode, set `context` to `NLD` or `SGP`, or to `GLOBAL` to accept any supported format.
    ///
    /// UK postcodes need PAF, Multiple Residence, Not Yet Built, PAF Alias, PAF Welsh, AddressBase or AddressBase Premium on your key. Eircodes need ECAD or ECAF. Dutch postcodes need Kadaster. Singapore postcodes need HERE Asia Pacific. Without a matching licence the request is rejected.
    ///
    /// An unfound postcode costs no lookup. A postcode that returns addresses costs one.
    ///
    /// ## Postcode not found
    ///
    /// Invalid postcodes do not affect your lookup balance. The API returns a `404` response with this body:
    ///
    /// ```json
    /// {
    ///   "code": 4040,
    ///   "message": "Postcode not found",
    ///   "suggestions": ["SW1A 0AA"]
    /// }
    /// ```
    ///
    /// ### Suggestions
    ///
    /// If a postcode cannot be found, the API returns the closest matching postcodes. It corrects common errors first (e.g. mixing up `O` and `0` or `I` and `1`).
    ///
    /// If the suggestion list is small (fewer than 3), the correct postcode is likely to be among them. Notify the user or trigger new searches immediately.
    ///
    /// The suggestion list is empty if the postcode has deviated too far from a valid postcode format.
    ///
    /// ## Paging
    ///
    /// A small number of postcodes return more than 100 premises. The API returns 100 addresses per page, so use `page` to paginate the result set.
    ///
    /// ## Multiple Residence
    ///
    /// With Multiple Residence on your key, each household in a shared building is its own row after the building's PAF row. The rows share the building's `udprn` and usually its `uprn`, and differ by `umprn`. Key each row on `umprn` where it is set, not `udprn`.
    ///
    /// ## Welsh addresses
    ///
    /// With PAF Welsh on your key, a premise in Wales that has a Welsh address appears twice: once in English and once in Welsh (e.g. post town `Newport` and `Casnewydd`). The two rows share `udprn` and `uprn`. `language` tells them apart (`en` or `cy`). Keep one row per `udprn` and `language` pair, or filter on the language you need.
    pub async fn postcodes(
        &self,
        request: crate::generated::requests::Postcodes,
    ) -> Result<crate::generated::models::PostcodeResponse, crate::Error> {
        self.send(request.into_request()).await
    }

    /// Availability
    ///
    /// Returns whether an API key can be used now, the search contexts it is licensed for and the context that best matches the caller's IP address. The response reports these as `available`, `contexts` and `context`.
    ///
    /// The endpoint accepts API keys (beginning `ak_`) and sub-licensed keys (beginning `sl_`), and needs no Management Key.
    ///
    /// A key that exists but cannot be used, because it has no lookups left or has breached a limit, returns `200` with `"available": false`. An unknown or malformed key returns an error.
    ///
    /// Supply a valid Management Key and the endpoint returns the key's private details instead, as `GET /keys/{key}/details` does. A Management Key that does not own the key is rejected.
    pub async fn key_availability(
        &self,
        request: crate::generated::requests::KeyAvailability,
    ) -> Result<crate::generated::models::ApiKeyResponse, crate::Error> {
        self.send(request.into_request()).await
    }

    /// Details
    ///
    /// Returns private data on a key: remaining lookups, licensed datasets, usage limits, notification settings and the search contexts the key can serve.
    ///
    /// Needs a Management Key: set one with [`ClientBuilder::management_key`](crate::ClientBuilder::management_key).
    pub async fn key_details(
        &self,
        request: crate::generated::requests::KeyDetails,
    ) -> Result<crate::generated::models::ApiKeyDetailsResponse, crate::Error> {
        self.send(request.into_request()).await
    }

    /// Update Details
    ///
    /// Updates a key's settings and returns its private details. Only the fields you send change. A key on an unlimited plan ignores changes to `datasets`, `daily_limit` and `monthly_limit`. Datasets set by your plan cannot be changed here: sending one with a different value returns a 400.
    ///
    /// Needs a Management Key: set one with [`ClientBuilder::management_key`](crate::ClientBuilder::management_key).
    pub async fn update_key_details(
        &self,
        request: crate::generated::requests::UpdateKeyDetails,
    ) -> Result<crate::generated::models::ApiKeyDetailsResponse, crate::Error> {
        self.send(request.into_request()).await
    }

    /// Usage Stats
    ///
    /// Reports the number of lookups a key consumed over a date range, as a total and a daily breakdown.
    ///
    /// The range defaults to the last 21 days. `start` and `end` take UNIX timestamps in milliseconds, and `end` defaults to the current time. The maximum range is 90 days.
    ///
    /// Query at most three tags at once.
    ///
    ///
    /// Needs a Management Key: set one with [`ClientBuilder::management_key`](crate::ClientBuilder::management_key).
    pub async fn key_usage(
        &self,
        request: crate::generated::requests::KeyUsage,
    ) -> Result<crate::generated::models::ApiKeyUsageResponse, crate::Error> {
        self.send(request.into_request()).await
    }

    /// Logs (CSV)
    ///
    /// Returns a CSV of the paid lookups made on a key, with the information recorded against each one.
    ///
    /// This method requires your Management Key, which can be found on your [accounts page](https://account.ideal-postcodes.co.uk/account).
    ///
    /// You can request a maximum interval of 90 days. Without a start or end date, the interval defaults to the last 21 days.
    ///
    /// The `Content-Type` returned is CSV (text/csv). For a non-200 response it reverts to JSON, with the error code and message in the body.
    ///
    /// ## CSV format
    ///
    /// The CSV has no header row. Columns, in order:
    ///
    /// 1. Timestamp (ISO 8601)
    /// 2. IP address the request was received from
    /// 3. Search term
    /// 4. URL the request originated from
    /// 5. Lookup type
    /// 6. Tags
    /// 7. Lookups consumed
    /// 8. Licensee name (sublicensing keys only)
    /// 9. Source IP address
    ///
    /// The source IP column carries the address forwarded in the `IDPC-Source-IP` header. It is only recorded for keys with IP address forwarding enabled, and only when the header holds a valid IP address. It is empty otherwise.
    ///
    /// ## Data redaction
    ///
    /// We redact Personally Identifiable Information (PII) in your usage log (including IP, source IP, search term and URL data) weekly.
    ///
    /// By default we redact PII older than 28 days. You can change this period from your dashboard.
    ///
    /// Set the interval to `0` days to prevent PII collection altogether.
    ///
    ///
    /// Needs a Management Key: set one with [`ClientBuilder::management_key`](crate::ClientBuilder::management_key).
    pub async fn key_logs(
        &self,
        request: crate::generated::requests::KeyLogs,
    ) -> Result<String, crate::Error> {
        self.send_text(request.into_request()).await
    }

    /// Cleanse Address
    ///
    /// Returns the closest match for a freeform address, with match levels for each element. The more impaired the input, the harder it is to cleanse.
    ///
    /// ## Match or no match
    ///
    /// Cleanse returns the nearest address whenever its search finds any candidate at all. Weak or nonsense input therefore usually comes back as an address in `match` with a low `confidence` and `fit` and its match levels at `MISSING`, not as a no-match. Decide whether a result is usable from its scores, not from its shape.
    ///
    /// A no-match has `match` set to null, `count`, `fit` and `confidence` at 0 and every match level at `NO_MATCH`. It is returned only when the input is too short to search or the search finds no candidate.
    ///
    /// ## Cost
    ///
    /// A response with an address in `match` costs a lookup, whatever its `confidence`. A no-match is free.
    ///
    /// ## Countries
    ///
    /// Cleanse defaults to the UK. Pass `context` with an ISO 3166-1 alpha-3 country code to cleanse an address elsewhere, e.g. `context=USA` or `context=FRA`. The address datasets your key is licensed for decide which countries it can cleanse.
    ///
    /// In Canada (`context=CAN`), cleanse is SERP certified under Canada Post's Software Evaluation and Recognition Program: a key with `serp` enabled cleanses against Canada Post address data, and `match.native` carries the validation record. Without it, Canada cleanses against the National Address Register (NAR).
    ///
    /// The response shape is the same for every country: a standardised address in `match`, the raw source record in `match.native` and the same confidence, fit and Match Level indicators. The Match Levels and confidence score are at their most discriminating for the UK, where cleanse runs against purpose-built indexes; elsewhere they are computed from the country's address dataset.
    ///
    /// ## Confidence score
    ///
    /// Two scores, each from 0 to 1, describe a match from opposite sides:
    ///
    /// - `confidence` is the share of the matched address that your input confirms. Each incorrect, missing or misspelt element lowers it, so an input without a postcode or post town scores lower even when the address is right. It is also lowered when another address matches the input nearly as well.
    /// - `fit` is the share of your input found in the matched address. Words the address does not explain lower it, so a wrong address scores a low fit.
    ///
    /// `count` is the number of candidate addresses the search considered, up to 10.
    ///
    /// Each element of the matched address also gets a Match Level:
    ///
    /// | Level | Meaning |
    /// | --- | --- |
    /// | `FULL` | The element appears in the input in full |
    /// | `PARTIAL` | The element appears in the input with small differences, such as an abbreviation or a typo |
    /// | `INCORRECT` | Only a trace of the element appears in the input. Words that happen to share a few letters with the element can produce this, even when the input has no such element |
    /// | `MISSING` | The element does not appear in the input |
    /// | `NA` | The matched address has no such element, such as an organisation on a residential address |
    /// | `NO_MATCH` | Returned only on a no-match |
    ///
    /// Typical UK results:
    ///
    /// | Input | `confidence` | `fit` |
    /// | --- | --- | --- |
    /// | Full address with postcode (`9 Malyons Road, Hextable, BR8 7RE`) | 0.82 | 1 |
    /// | Correct address without postcode or post town (`9 malyons rd hextable`) | 0.49 | 0.89 |
    /// | Address that does not exist (`Flat 2, 1 Nowhere Lane, Atlantis AT1 1AA`) | 0.24 | 0.47 |
    /// | Nonsense (`asdf qwerty`) | 0 | 0 |
    ///
    /// ### Choosing a confidence score threshold
    ///
    /// Confidence alone does not separate a wrong address from a correct one given with little detail: both can score around 0.2 to 0.3. Read `fit` alongside it. A reasonable starting rule is to accept a match when `fit` is at least 0.8 and `confidence` is at least 0.2, then tune both against your own data.
    ///
    /// Inputs differ widely between address cleanse projects. Within a project, though, they tend to repeat the same errors. Some datasets are keyed in by hand and prone to typos. Others have a persistently missing data point such as organisation name or postcode. There is no absolute threshold. Set it project by project, based on the systematic errors in the data and your business goals.
    ///
    /// To set a threshold, load a subset of the dataset into a spreadsheet application like Excel and sort on the score. Scrolling from top to bottom shows matches from best to worst. As you reach the lower quality searches you can judge roughly:
    ///
    /// - Which confidence scores indicate ambiguous matches (i.e. up to building level only)
    /// - Which confidence scores indicate a poor or no match (i.e. the nearest matching address is too far from the input address)
    ///
    /// Depending on your business goals, you can also use the Match Levels to determine an acceptable match. You may need to match only up to the thoroughfare or building name, or accurate organisation names may matter.
    pub async fn address_cleanse(
        &self,
        request: crate::generated::requests::AddressCleanse,
    ) -> Result<crate::generated::models::CleanseResponse, crate::Error> {
        self.send(request.into_request()).await
    }

    /// Find Address
    ///
    /// Returns address suggestions for a partial address, ordered by relevance. Use it to power real-time address autofill.
    ///
    /// To add address autocomplete to a form without calling this API directly, use [Address Finder](https://docs.ideal-postcodes.co.uk/docs/address-finder).
    ///
    /// ## API usage
    ///
    /// Address autocomplete takes two requests:
    ///
    /// 1. Fetch address suggestions as the user types, with this request
    /// 2. Pass the `id` of the suggestion the user picks to Resolve Address for the complete address
    ///
    /// ## Context
    ///
    /// `context` limits the search, usually to a single country. It defaults to `GBR`, and an unrecognised context falls back to that default. If your key is not licensed for the datasets covering the context, the request is rejected.
    ///
    /// Querying a full postcode within a supported context returns the entire address list for that postcode.
    ///
    /// ## Query filters
    ///
    /// Refine results with filter parameters. For example, a `postcode` filter of `sw1a2aa` restricts results to postcode `SW1A 2AA`.
    ///
    /// UK filter values ignore case. Postcode and post town filters also ignore spaces, so `postcode` values `sw1a2aa` and `SW1A 2AA` are the same filter. Stripping spaces can change the meaning of a partial value: a `postcode_outward` of `TA1 2` is read as `TA12`, a different district. Send whole outward codes, sectors and postcodes.
    ///
    /// For UK addresses, filter by town with `post_town` and by postcode with `postcode`, rather than `city` and `postal_code`.
    ///
    /// To apply multiple terms to one filter, pass a comma-separated list. For example, a `postcode_outward` of `e1,e2,e3` combines the result sets for E1, E2 and E3. Unless otherwise specified, all filters support multiple terms.
    ///
    /// Different filters combine with `AND` logic: `su_organisation_indicator` set to `Y` with `postcode_area` set to `n` returns small user organisations in the N postcode area only. The maximum is **8** filter terms.
    ///
    /// The API does not check filter names or values:
    ///
    /// - An unrecognised filter name is ignored, and results are returned as if it were absent
    /// - A value that matches no address, such as a postcode that does not exist, returns an empty `hits` list with code `2000`
    ///
    /// Neither returns an error or affects your lookup balance. Check parameter names against this reference, and treat an empty `hits` list after filtering as a possible bad value, not proof that no address exists.
    ///
    /// ## Address bias
    ///
    /// Bias parameters carry the `bias_` prefix and favour addresses rather than restricting the set. For example, set `bias_postcode_area` to `SW,SE` to favour addresses in the `SW` and `SE` postcode areas.
    ///
    /// A bias adds a fixed amount to the relevance of each matching address:
    ///
    /// - It reorders addresses that match the query about equally well. For `downing street`, a `bias_post_town` of `Preston` brings the Preston addresses to the top
    /// - It does not lift an address above others that match the query more closely. For `10 downing street`, a `bias_post_town` of `London` still ranks the London address, which also carries an organisation name, below closer matches in other towns
    /// - It never adds an address that does not match the query
    ///
    /// When results must come from an area, use a filter such as `post_town` or `postcode_area` instead.
    ///
    /// An unrecognised bias name or a value that matches nothing has no effect and returns no error, so a misspelt bias looks like a bias that did nothing.
    ///
    /// For UK addresses, bias by town with `bias_post_town`. `bias_city` applies to other countries only.
    ///
    /// Multiple bias terms are allowed unless stated otherwise, with a combined maximum of **5**.
    ///
    /// ## Results
    ///
    /// `limit` defaults to 10 and is capped at 100. A query that is a full UK postcode returns every address at that postcode, up to 100, whatever `limit` says.
    ///
    /// Hits are ordered by relevance but carry no score, and the API returns its closest matches even for an unlikely query. A hit is a candidate, not a confirmed match. To check whether an address exists, send it to Cleanse Address, which returns a match with a confidence score or no match.
    ///
    /// Hits that match the query about equally well have no fixed order. Identical requests may return them in a different order, and a smaller `limit` is not the start of a larger one: for `10 downing street`, the top hit at a `limit` of 5 is missing at a `limit` of 3. Request the number of suggestions you show, and do not rely on position among close matches.
    ///
    /// ## Suggestion format
    ///
    /// The suggestion format is subject to change. We recommend using the suggestion as-is to avoid integration issues.
    ///
    /// ## Rate limiting and cost
    ///
    /// The default rate limit is 3,000 requests per 5 minutes, counted per key and IP address. The `X-RateLimit-Limit`, `X-RateLimit-Remaining` and `X-RateLimit-Reset` headers report where you stand.
    ///
    /// Suggestions do not draw on your lookup balance. Resolving a suggestion to a full address costs a lookup.
    ///
    /// Suggestions are meant to be followed by a resolve. We rate limit and then suspend integrations that repeatedly fetch suggestions without resolving any.
    pub async fn find_address(
        &self,
        request: crate::generated::requests::FindAddress,
    ) -> Result<crate::generated::models::AutocompleteResponse, crate::Error> {
        self.send(request.into_request()).await
    }

    /// Resolve Address
    ///
    /// Returns the complete address for an autocomplete suggestion, identified by its address ID.
    ///
    /// This is the step of the autocomplete flow that costs a lookup. Fetching suggestions does not draw on your balance.
    ///
    /// The API returns resolved addresses, including addresses outside the UK, in a UK format (up to 3 address lines) using UK nomenclature such as postcode and county.
    ///
    /// An ID that matches no address returns `404`.
    pub async fn resolve_address(
        &self,
        request: crate::generated::requests::ResolveAddress,
    ) -> Result<crate::generated::models::GbrResolveAddressResponse, crate::Error> {
        self.send(request.into_request()).await
    }

    /// Extract Addresses
    ///
    /// Returns a list of UK addresses matching the query, ordered by relevance score. `limit` defaults to 10 and caps at 100. `page` defaults to 0.
    ///
    /// You may only extract a single address from each request. To extract multiple addresses, you must perform an individual request for each address.
    ///
    /// If the query is a valid postcode, the API returns the whole address list for that postcode and raises the limit to 100. Use `page` to reach the rest of a postcode holding more than 100 premises. You cannot page beyond 10,000 results.
    ///
    /// Your key needs at least one of PAF, Multiple Residence, Not Yet Built, PAF Alias, PAF Welsh, AddressBase or AddressBase Premium. Without one the request is rejected.
    ///
    /// A request that returns at least one address costs a lookup. Empty result sets are free.
    ///
    /// ## Reverse geocoding
    ///
    /// Return the addresses around a point with the `lon` and `lat` parameters. The search radius is 100m and the API sorts addresses by distance from the point.
    ///
    /// ## Filters
    ///
    /// Narrow your results with filter parameters that correspond with an address attribute.
    ///
    /// For instance, a `postcode` filter of `sw1a2aa` restricts results to postcode `SW1A 2AA`.
    ///
    /// If a filter term is invalid, such as a `postcode` of `SW1A2AAA`, the API returns an empty result set and charges no lookup.
    ///
    /// You can also scope using multiple terms for the same filter with a comma-separated list of terms. For example, a `postcode_outward` of `e1,e2,e3` restricts results to the E1, E2 and E3 outward codes. Multiple terms are `OR`'ed, i.e. the matching result sets are combined.
    ///
    /// All filters can accept multiple terms unless stated otherwise below.
    ///
    /// Multiple filters can also be combined. For example, `su_organisation_indicator` set to `Y` with `postcode_area` set to `n` restricts results to small user organisations in the N postcode area. Multiple filters are `AND`'ed, i.e. each additional filter narrows the result set.
    ///
    /// A combined maximum of 8 terms is allowed across all filters.
    ///
    /// ## Biases
    ///
    /// You can boost address results that correspond with a given address attribute. All bias searches are prefixed with `bias_`.
    ///
    /// Biased searches, unlike filtered searches, still allow unmatched addresses to appear. They rank lower.
    ///
    /// For instance, you can boost addresses in postcode areas `SW` and `SE` by setting `bias_postcode_area` to `SW,SE`.
    ///
    /// If a bias term is invalid, such as a `bias_postcode` of `SW1A2AAA`, no bias is applied.
    ///
    /// You may scope using multiple terms for the same bias with a comma-separated list of terms. For example, a `bias_postcode_outward` of `e1,e2,e3` prefers results in the `E1`, `E2` and `E3` outward codes.
    ///
    /// All biases can accept multiple terms unless stated otherwise below.
    ///
    /// A combined maximum of 5 terms is allowed across all biases.
    ///
    /// ## Search by postcode and building name or number
    ///
    /// Search by postcode and building attribute with the `postcode` filter and the query. For example, to find "SW1A 2AA Prime Minister", set `postcode` to `sw1a2aa` and the query to `prime minister`.
    ///
    /// Using a filter means a postcode mismatch returns no results and costs no lookup.
    ///
    /// ### Search by UPRN
    ///
    /// Search by UPRN with the `uprn` filter and no query. For example, set `uprn` to `100`.
    pub async fn addresses(
        &self,
        request: crate::generated::requests::Addresses,
    ) -> Result<crate::generated::models::AddressResponse, crate::Error> {
        self.send(request.into_request()).await
    }

    /// Find Place
    ///
    /// Returns place suggestions for a query, ranked by relevance. Places cover countries, administrative areas at every level (such as states, counties and districts), capitals and towns that are the seat of an administrative area. Other towns and villages are not covered, nor are districts within a town or city: a county seat matches, a district inside it does not. Historical places are excluded.
    ///
    /// ## Implementing place autocomplete
    ///
    /// Retrieving a full place takes two requests:
    ///
    /// 1. Fetch suggestions from `/places`
    /// 2. Fetch the place using the `id` on a suggestion
    ///
    /// A query returns at most 10 suggestions. An empty query returns an empty result set. Show users the `descriptive_name`. The API drops suggestions that share one, so each name in a response identifies a single place.
    ///
    /// ## Rate limiting and cost
    ///
    /// The rate limit is 3,000 requests per 5 minutes.
    ///
    /// `/places` does not decrement your lookup balance, but resolving a suggestion to a full place does. We rate limit and then suspend integrations that repeatedly call `/places` without resolving.
    pub async fn find_place(
        &self,
        request: crate::generated::requests::FindPlace,
    ) -> Result<crate::generated::models::PlaceResponse, crate::Error> {
        self.send(request.into_request()).await
    }

    /// Resolve Place
    ///
    /// Returns the full place for a place ID taken from a `/places` suggestion.
    ///
    /// On top of the fields carried by the suggestion, the response adds coordinates, language and the underlying dataset record.
    ///
    /// Each request decrements your lookup balance. An unknown ID returns `404`.
    pub async fn resolve_place(
        &self,
        request: crate::generated::requests::ResolvePlace,
    ) -> Result<crate::generated::models::ResolvePlaceResponse, crate::Error> {
        self.send(request.into_request()).await
    }

    /// List
    ///
    /// Returns a key's licensees, oldest first, up to 100 per request. The list omits cancelled licensees. The key must be enabled for sublicensing.
    ///
    /// Needs a Management Key: set one with [`ClientBuilder::management_key`](crate::ClientBuilder::management_key).
    pub async fn list_licensees(
        &self,
        request: crate::generated::requests::ListLicensees,
    ) -> Result<crate::generated::models::LicenseesResponse, crate::Error> {
        self.send(request.into_request()).await
    }

    /// Create
    ///
    /// Creates a licensee on a key and returns it with its generated `sl_` key. The key must be enabled for sublicensing.
    ///
    /// Needs a Management Key: set one with [`ClientBuilder::management_key`](crate::ClientBuilder::management_key).
    pub async fn create_licensee(
        &self,
        request: crate::generated::requests::CreateLicensee,
    ) -> Result<crate::generated::models::LicenseeResponse, crate::Error> {
        self.send(request.into_request()).await
    }

    /// Retrieve
    ///
    /// Returns a licensee by its `sl_` key. A cancelled or unknown licensee returns `404`.
    ///
    /// Needs a Management Key: set one with [`ClientBuilder::management_key`](crate::ClientBuilder::management_key).
    pub async fn retrieve_licensee(
        &self,
        request: crate::generated::requests::RetrieveLicensee,
    ) -> Result<crate::generated::models::LicenseeResponse, crate::Error> {
        self.send(request.into_request()).await
    }

    /// Cancel
    ///
    /// Cancels a licensee. Its key stops working and it drops out of the licensee list. Contact us to reverse it.
    ///
    /// Needs a Management Key: set one with [`ClientBuilder::management_key`](crate::ClientBuilder::management_key).
    pub async fn delete_licensee(
        &self,
        request: crate::generated::requests::DeleteLicensee,
    ) -> Result<crate::generated::models::DeleteLicenseeResponse, crate::Error> {
        self.send(request.into_request()).await
    }

    /// Update
    ///
    /// Updates a licensee's address, postcode, allowed URLs and daily limit. Returns the updated licensee. The name is fixed at creation.
    ///
    /// Needs a Management Key: set one with [`ClientBuilder::management_key`](crate::ClientBuilder::management_key).
    pub async fn update_licensee(
        &self,
        request: crate::generated::requests::UpdateLicensee,
    ) -> Result<crate::generated::models::LicenseeResponse, crate::Error> {
        self.send(request.into_request()).await
    }

    /// Regenerate Key
    ///
    /// Regenerates a licensee's key and returns the licensee with the new key. The previous key stops working immediately, so update any integration that uses it.
    ///
    /// Needs a Management Key: set one with [`ClientBuilder::management_key`](crate::ClientBuilder::management_key).
    pub async fn regenerate_licensee_key(
        &self,
        request: crate::generated::requests::RegenerateLicenseeKey,
    ) -> Result<crate::generated::models::LicenseeResponse, crate::Error> {
        self.send(request.into_request()).await
    }

    /// List
    ///
    /// Returns every configuration stored against a key, oldest first.
    ///
    /// Needs a Management Key: set one with [`ClientBuilder::management_key`](crate::ClientBuilder::management_key).
    pub async fn list_configs(
        &self,
        request: crate::generated::requests::ListConfigs,
    ) -> Result<crate::generated::models::ConfigsResponse, crate::Error> {
        self.send(request.into_request()).await
    }

    /// Create
    ///
    /// Creates a named configuration on a key and returns it.
    ///
    /// Needs a Management Key: set one with [`ClientBuilder::management_key`](crate::ClientBuilder::management_key).
    pub async fn create_config(
        &self,
        request: crate::generated::requests::CreateConfig,
    ) -> Result<crate::generated::models::ConfigResponse, crate::Error> {
        self.send(request.into_request()).await
    }

    /// Retrieve
    ///
    /// Returns a configuration by name. This request needs no Management Key, so a browser integration can read its own configuration at runtime.
    pub async fn retrieve_config(
        &self,
        request: crate::generated::requests::RetrieveConfig,
    ) -> Result<crate::generated::models::ConfigResponse, crate::Error> {
        self.send(request.into_request()).await
    }

    /// Delete
    ///
    /// Permanently deletes a configuration object.
    ///
    /// Needs a Management Key: set one with [`ClientBuilder::management_key`](crate::ClientBuilder::management_key).
    pub async fn delete_config(
        &self,
        request: crate::generated::requests::DeleteConfig,
    ) -> Result<crate::generated::models::DeleteConfigResponse, crate::Error> {
        self.send(request.into_request()).await
    }

    /// Update
    ///
    /// Replaces a configuration's payload and returns the updated configuration. The name is fixed at creation.
    ///
    /// Needs a Management Key: set one with [`ClientBuilder::management_key`](crate::ClientBuilder::management_key).
    pub async fn update_config(
        &self,
        request: crate::generated::requests::UpdateConfig,
    ) -> Result<crate::generated::models::ConfigResponse, crate::Error> {
        self.send(request.into_request()).await
    }

    /// Email Validation
    ///
    /// Validates an email address and reports whether it is deliverable.
    ///
    /// Requires an API key licensed for email validation. A query over 320 characters is rejected.
    ///
    /// A validated address decrements your lookup balance. An address the API cannot check returns `unknown` and costs no lookup. An address whose domain does not resolve, or publishes no MX records, returns `not_deliverable` and also costs no lookup. Only those two domain failures populate `suggestions`. Every other response returns an empty list.
    ///
    /// Use `test@iddqd.org` to test your integration. It always returns the same `deliverable` response, costs no lookup and works on a key without email validation. The query is matched ignoring case and surrounding whitespace.
    pub async fn email_validation(
        &self,
        request: crate::generated::requests::EmailValidation,
    ) -> Result<crate::generated::models::EmailResponse, crate::Error> {
        self.send(request.into_request()).await
    }

    /// Phone Number Validation
    ///
    /// Validates a phone number and returns its country, its national and international formats and the network it was originally assigned to.
    ///
    /// Requires an API key licensed for phone validation.
    ///
    /// Every query other than the test numbers below decrements your lookup balance, including a number that fails to parse and a number reported as invalid.
    ///
    /// Use a test number to test your integration. Each always returns the same response, costs no lookup and works on a key without phone validation.
    ///
    /// | Test number | Response |
    /// | --- | --- |
    /// | `+447700900000` | A valid UK mobile number |
    /// | `+12025550100` | A valid US mobile number |
    ///
    /// Any format of a test number is accepted, such as `447700900000`, `00447700900000` or `+1 (202) 555-0100`. In a URL, encode the `+` as `%2B`.
    pub async fn phone_number_validation(
        &self,
        request: crate::generated::requests::PhoneNumberValidation,
    ) -> Result<crate::generated::models::PhoneNumberResponse, crate::Error> {
        self.send(request.into_request()).await
    }
}
