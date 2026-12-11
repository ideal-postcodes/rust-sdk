// Generated from the OpenAPI spec. Do not edit.

/// A South Korean road name address (도로명주소) as published by the Ministry of the Interior and Safety (MOIS).
///
/// Every address is indexed twice, once in Hangul and once in Revised Romanization. `line_1` and `line_2` follow the language of the matched document; the API returns the underlying MOIS fields under their original Hangul names.
///
/// Korean-named fields are empty strings when the source record does not carry a value.
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct MoisAddress {
    /// Globally unique internally generated identifier for an address
    ///
    /// Always sent by the API.
    pub id: Option<String>,
    /// Dataset the address originates from.
    ///
    ///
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
    /// Jibeon (land lot) number: `지번본번_번지` and `지번부번_호` joined by a hyphen.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub address: Option<String>,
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
    /// Preferred city name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub city: Option<String>,
    /// Preferred province name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub province: Option<String>,
    /// Legal town name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 법정읍면동명: Option<String>,
    /// Legal district code.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 법정동코드: Option<String>,
    /// Legal name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 법정리명: Option<String>,
    /// Note 1.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 비고1: Option<String>,
    /// Note 2.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 비고2: Option<String>,
    /// Changed street name address.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 변동전도로명주소: Option<String>,
    /// Change history information.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 변경이력정보: Option<String>,
    /// Change history reason.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 변경이력사유: Option<String>,
    /// Previous road name address.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 변경전_도로명주소: Option<String>,
    /// Change reason.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 변경사유: Option<String>,
    /// Change reason code.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 변경사유코드: Option<String>,
    /// Floor serial number.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 층일련번호: Option<String>,
    /// Floor name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 층명칭: Option<String>,
    /// Is representative address.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 대표지번여부: Option<String>,
    /// Is representative.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 대표여부: Option<String>,
    /// Bulk delivery location name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 다량배달처명: Option<String>,
    /// Building serial number.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 동일련번호: Option<String>,
    /// Building name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 동명칭: Option<String>,
    /// Road name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 도로명: Option<String>,
    /// Romanised road name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 도로명_로마자: Option<String>,
    /// Road name number.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 도로명번호: Option<String>,
    /// Road name code.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 도로명코드: Option<String>,
    /// Road name code creation date.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 도로명코드_고시일자: Option<String>,
    /// Road name code deletion date.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 도로명코드_말소일자: Option<String>,
    /// Town classification.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 읍면동구분: Option<String>,
    /// Town serial number.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 읍면동일련번호: Option<String>,
    /// Town code.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 읍면동코드: Option<String>,
    /// Town name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 읍면동명: Option<String>,
    /// Romanised town name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 읍면동명_로마자: Option<String>,
    /// Building name in building register.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 건축물대장_건물명: Option<String>,
    /// Building number.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 건물본번: Option<String>,
    /// Building sub-number.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 건물부번: Option<String>,
    /// Building management number.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 건물관리번호: Option<String>,
    /// Basic area number.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 기초구역번호: Option<String>,
    /// Is apartment.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 공동주택여부: Option<String>,
    /// Creation date.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 고시일자: Option<String>,
    /// Management number.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 관리번호: Option<String>,
    /// Administrative district code.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 행정동코드: Option<String>,
    /// Administrative district name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 행정동명: Option<String>,
    /// Unit serial number.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 호일련번호: Option<String>,
    /// Unit name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 호명칭: Option<String>,
    /// Unit suffix serial number.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 호접미사일련번호: Option<String>,
    /// Unit suffix name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 호접미사명칭: Option<String>,
    /// Movement reason code.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 이동사유코드: Option<String>,
    /// Serial number.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 일련번호: Option<String>,
    /// Address serial number.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 지번일련번호: Option<String>,
    /// Jibeon (land lot) main number.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 지번본번_번지: Option<String>,
    /// Jibeon (land lot) sub-number.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 지번부번_호: Option<String>,
    /// Is basement.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 지하구분: Option<String>,
    /// Level (ground level, underground, aerial).
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 지하여부: Option<String>,
    /// Is mountain.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 산여부: Option<String>,
    /// Upper road name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 상위도로명: Option<String>,
    /// Upper road name number.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 상위도로명번호: Option<String>,
    /// Detailed building name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 상세건물명: Option<String>,
    /// Whether detailed address assigned.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 상세주소_부여여부: Option<String>,
    /// Whether detailed address exists.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 상세주소여부: Option<String>,
    /// In use.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 사용여부: Option<String>,
    /// City name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 시도명: Option<String>,
    /// Romanised city name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 시도명_로마자: Option<String>,
    /// District (sigungu) building name, as recorded in the address DB (주소DB).
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 시군구_건물명: Option<String>,
    /// District code.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 시군구코드: Option<String>,
    /// District name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 시군구명: Option<String>,
    /// Romanised district name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 시군구명_로마자: Option<String>,
    /// District (sigungu) building name, as recorded in the building and PO box DBs (건물DB, 사서함주소DB).
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 시군구용_건물명: Option<String>,
    /// Postal sequence number.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 우편일련번호: Option<String>,
    /// Postal code.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 우편번호: Option<String>,
    /// Postal code serial number.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 우편번호_일련번호: Option<String>,
    /// English legal name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 영문_법정리명: Option<String>,
    /// English town name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 영문읍면동명: Option<String>,
    /// English legal town name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 영문_법정읍면동명: Option<String>,
    /// English road name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 영문도로명: Option<String>,
    /// English city name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 영문시도명: Option<String>,
    /// English district name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub 영문시군구명: Option<String>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for MoisAddress {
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
            city: crate::runtime::take(&mut m, "city"),
            province: crate::runtime::take(&mut m, "province"),
            법정읍면동명: crate::runtime::take(&mut m, "법정읍면동명"),
            법정동코드: crate::runtime::take(&mut m, "법정동코드"),
            법정리명: crate::runtime::take(&mut m, "법정리명"),
            비고1: crate::runtime::take(&mut m, "비고1"),
            비고2: crate::runtime::take(&mut m, "비고2"),
            변동전도로명주소: crate::runtime::take(&mut m, "변동전도로명주소"),
            변경이력정보: crate::runtime::take(&mut m, "변경이력정보"),
            변경이력사유: crate::runtime::take(&mut m, "변경이력사유"),
            변경전_도로명주소: crate::runtime::take(&mut m, "변경전_도로명주소"),
            변경사유: crate::runtime::take(&mut m, "변경사유"),
            변경사유코드: crate::runtime::take(&mut m, "변경사유코드"),
            층일련번호: crate::runtime::take(&mut m, "층일련번호"),
            층명칭: crate::runtime::take(&mut m, "층명칭"),
            대표지번여부: crate::runtime::take(&mut m, "대표지번여부"),
            대표여부: crate::runtime::take(&mut m, "대표여부"),
            다량배달처명: crate::runtime::take(&mut m, "다량배달처명"),
            동일련번호: crate::runtime::take(&mut m, "동일련번호"),
            동명칭: crate::runtime::take(&mut m, "동명칭"),
            도로명: crate::runtime::take(&mut m, "도로명"),
            도로명_로마자: crate::runtime::take(&mut m, "도로명_로마자"),
            도로명번호: crate::runtime::take(&mut m, "도로명번호"),
            도로명코드: crate::runtime::take(&mut m, "도로명코드"),
            도로명코드_고시일자: crate::runtime::take(&mut m, "도로명코드_고시일자"),
            도로명코드_말소일자: crate::runtime::take(&mut m, "도로명코드_말소일자"),
            읍면동구분: crate::runtime::take(&mut m, "읍면동구분"),
            읍면동일련번호: crate::runtime::take(&mut m, "읍면동일련번호"),
            읍면동코드: crate::runtime::take(&mut m, "읍면동코드"),
            읍면동명: crate::runtime::take(&mut m, "읍면동명"),
            읍면동명_로마자: crate::runtime::take(&mut m, "읍면동명_로마자"),
            건축물대장_건물명: crate::runtime::take(&mut m, "건축물대장_건물명"),
            건물본번: crate::runtime::take(&mut m, "건물본번"),
            건물부번: crate::runtime::take(&mut m, "건물부번"),
            건물관리번호: crate::runtime::take(&mut m, "건물관리번호"),
            기초구역번호: crate::runtime::take(&mut m, "기초구역번호"),
            공동주택여부: crate::runtime::take(&mut m, "공동주택여부"),
            고시일자: crate::runtime::take(&mut m, "고시일자"),
            관리번호: crate::runtime::take(&mut m, "관리번호"),
            행정동코드: crate::runtime::take(&mut m, "행정동코드"),
            행정동명: crate::runtime::take(&mut m, "행정동명"),
            호일련번호: crate::runtime::take(&mut m, "호일련번호"),
            호명칭: crate::runtime::take(&mut m, "호명칭"),
            호접미사일련번호: crate::runtime::take(&mut m, "호접미사일련번호"),
            호접미사명칭: crate::runtime::take(&mut m, "호접미사명칭"),
            이동사유코드: crate::runtime::take(&mut m, "이동사유코드"),
            일련번호: crate::runtime::take(&mut m, "일련번호"),
            지번일련번호: crate::runtime::take(&mut m, "지번일련번호"),
            지번본번_번지: crate::runtime::take(&mut m, "지번본번_번지"),
            지번부번_호: crate::runtime::take(&mut m, "지번부번_호"),
            지하구분: crate::runtime::take(&mut m, "지하구분"),
            지하여부: crate::runtime::take(&mut m, "지하여부"),
            산여부: crate::runtime::take(&mut m, "산여부"),
            상위도로명: crate::runtime::take(&mut m, "상위도로명"),
            상위도로명번호: crate::runtime::take(&mut m, "상위도로명번호"),
            상세건물명: crate::runtime::take(&mut m, "상세건물명"),
            상세주소_부여여부: crate::runtime::take(&mut m, "상세주소_부여여부"),
            상세주소여부: crate::runtime::take(&mut m, "상세주소여부"),
            사용여부: crate::runtime::take(&mut m, "사용여부"),
            시도명: crate::runtime::take(&mut m, "시도명"),
            시도명_로마자: crate::runtime::take(&mut m, "시도명_로마자"),
            시군구_건물명: crate::runtime::take(&mut m, "시군구_건물명"),
            시군구코드: crate::runtime::take(&mut m, "시군구코드"),
            시군구명: crate::runtime::take(&mut m, "시군구명"),
            시군구명_로마자: crate::runtime::take(&mut m, "시군구명_로마자"),
            시군구용_건물명: crate::runtime::take(&mut m, "시군구용_건물명"),
            우편일련번호: crate::runtime::take(&mut m, "우편일련번호"),
            우편번호: crate::runtime::take(&mut m, "우편번호"),
            우편번호_일련번호: crate::runtime::take(&mut m, "우편번호_일련번호"),
            영문_법정리명: crate::runtime::take(&mut m, "영문_법정리명"),
            영문읍면동명: crate::runtime::take(&mut m, "영문읍면동명"),
            영문_법정읍면동명: crate::runtime::take(&mut m, "영문_법정읍면동명"),
            영문도로명: crate::runtime::take(&mut m, "영문도로명"),
            영문시도명: crate::runtime::take(&mut m, "영문시도명"),
            영문시군구명: crate::runtime::take(&mut m, "영문시군구명"),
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
        crate::runtime::put(&mut m, "city", &self.city);
        crate::runtime::put(&mut m, "province", &self.province);
        crate::runtime::put(&mut m, "법정읍면동명", &self.법정읍면동명);
        crate::runtime::put(&mut m, "법정동코드", &self.법정동코드);
        crate::runtime::put(&mut m, "법정리명", &self.법정리명);
        crate::runtime::put(&mut m, "비고1", &self.비고1);
        crate::runtime::put(&mut m, "비고2", &self.비고2);
        crate::runtime::put(&mut m, "변동전도로명주소", &self.변동전도로명주소);
        crate::runtime::put(&mut m, "변경이력정보", &self.변경이력정보);
        crate::runtime::put(&mut m, "변경이력사유", &self.변경이력사유);
        crate::runtime::put(&mut m, "변경전_도로명주소", &self.변경전_도로명주소);
        crate::runtime::put(&mut m, "변경사유", &self.변경사유);
        crate::runtime::put(&mut m, "변경사유코드", &self.변경사유코드);
        crate::runtime::put(&mut m, "층일련번호", &self.층일련번호);
        crate::runtime::put(&mut m, "층명칭", &self.층명칭);
        crate::runtime::put(&mut m, "대표지번여부", &self.대표지번여부);
        crate::runtime::put(&mut m, "대표여부", &self.대표여부);
        crate::runtime::put(&mut m, "다량배달처명", &self.다량배달처명);
        crate::runtime::put(&mut m, "동일련번호", &self.동일련번호);
        crate::runtime::put(&mut m, "동명칭", &self.동명칭);
        crate::runtime::put(&mut m, "도로명", &self.도로명);
        crate::runtime::put(&mut m, "도로명_로마자", &self.도로명_로마자);
        crate::runtime::put(&mut m, "도로명번호", &self.도로명번호);
        crate::runtime::put(&mut m, "도로명코드", &self.도로명코드);
        crate::runtime::put(&mut m, "도로명코드_고시일자", &self.도로명코드_고시일자);
        crate::runtime::put(&mut m, "도로명코드_말소일자", &self.도로명코드_말소일자);
        crate::runtime::put(&mut m, "읍면동구분", &self.읍면동구분);
        crate::runtime::put(&mut m, "읍면동일련번호", &self.읍면동일련번호);
        crate::runtime::put(&mut m, "읍면동코드", &self.읍면동코드);
        crate::runtime::put(&mut m, "읍면동명", &self.읍면동명);
        crate::runtime::put(&mut m, "읍면동명_로마자", &self.읍면동명_로마자);
        crate::runtime::put(&mut m, "건축물대장_건물명", &self.건축물대장_건물명);
        crate::runtime::put(&mut m, "건물본번", &self.건물본번);
        crate::runtime::put(&mut m, "건물부번", &self.건물부번);
        crate::runtime::put(&mut m, "건물관리번호", &self.건물관리번호);
        crate::runtime::put(&mut m, "기초구역번호", &self.기초구역번호);
        crate::runtime::put(&mut m, "공동주택여부", &self.공동주택여부);
        crate::runtime::put(&mut m, "고시일자", &self.고시일자);
        crate::runtime::put(&mut m, "관리번호", &self.관리번호);
        crate::runtime::put(&mut m, "행정동코드", &self.행정동코드);
        crate::runtime::put(&mut m, "행정동명", &self.행정동명);
        crate::runtime::put(&mut m, "호일련번호", &self.호일련번호);
        crate::runtime::put(&mut m, "호명칭", &self.호명칭);
        crate::runtime::put(&mut m, "호접미사일련번호", &self.호접미사일련번호);
        crate::runtime::put(&mut m, "호접미사명칭", &self.호접미사명칭);
        crate::runtime::put(&mut m, "이동사유코드", &self.이동사유코드);
        crate::runtime::put(&mut m, "일련번호", &self.일련번호);
        crate::runtime::put(&mut m, "지번일련번호", &self.지번일련번호);
        crate::runtime::put(&mut m, "지번본번_번지", &self.지번본번_번지);
        crate::runtime::put(&mut m, "지번부번_호", &self.지번부번_호);
        crate::runtime::put(&mut m, "지하구분", &self.지하구분);
        crate::runtime::put(&mut m, "지하여부", &self.지하여부);
        crate::runtime::put(&mut m, "산여부", &self.산여부);
        crate::runtime::put(&mut m, "상위도로명", &self.상위도로명);
        crate::runtime::put(&mut m, "상위도로명번호", &self.상위도로명번호);
        crate::runtime::put(&mut m, "상세건물명", &self.상세건물명);
        crate::runtime::put(&mut m, "상세주소_부여여부", &self.상세주소_부여여부);
        crate::runtime::put(&mut m, "상세주소여부", &self.상세주소여부);
        crate::runtime::put(&mut m, "사용여부", &self.사용여부);
        crate::runtime::put(&mut m, "시도명", &self.시도명);
        crate::runtime::put(&mut m, "시도명_로마자", &self.시도명_로마자);
        crate::runtime::put(&mut m, "시군구_건물명", &self.시군구_건물명);
        crate::runtime::put(&mut m, "시군구코드", &self.시군구코드);
        crate::runtime::put(&mut m, "시군구명", &self.시군구명);
        crate::runtime::put(&mut m, "시군구명_로마자", &self.시군구명_로마자);
        crate::runtime::put(&mut m, "시군구용_건물명", &self.시군구용_건물명);
        crate::runtime::put(&mut m, "우편일련번호", &self.우편일련번호);
        crate::runtime::put(&mut m, "우편번호", &self.우편번호);
        crate::runtime::put(&mut m, "우편번호_일련번호", &self.우편번호_일련번호);
        crate::runtime::put(&mut m, "영문_법정리명", &self.영문_법정리명);
        crate::runtime::put(&mut m, "영문읍면동명", &self.영문읍면동명);
        crate::runtime::put(&mut m, "영문_법정읍면동명", &self.영문_법정읍면동명);
        crate::runtime::put(&mut m, "영문도로명", &self.영문도로명);
        crate::runtime::put(&mut m, "영문시도명", &self.영문시도명);
        crate::runtime::put(&mut m, "영문시군구명", &self.영문시군구명);
        m
    }
}

crate::runtime::object_serde!(MoisAddress);
