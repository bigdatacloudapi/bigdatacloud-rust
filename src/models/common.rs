use serde::{Deserialize, Serialize};

model! {
    /// An ISO 639 administrative language of a country.
    pub struct IsoLanguage {
        iso_alpha3: String,
        iso_alpha2: String,
        iso_name: String,
        native_name: String,
    }
}

model! {
    /// ISO 4217 currency metadata.
    pub struct Currency {
        numeric_code: i64,
        code: String,
        name: String,
        minor_units: i64,
    }
}

model! {
    /// A World Bank region or income classification.
    pub struct WorldBankClass {
        id: String,
        iso2_code: String,
        value: String,
    }
}

response! {
    /// Country reference data.
    ///
    /// `raw()` is populated when this value is the country-info response.
    /// Nested under another response, `raw()` is null and unknown fields still land in `extra`.
    pub struct Country {
        iso_alpha2: String,
        iso_alpha3: String,
        m49_code: i64,
        name: String,
        iso_name: String,
        iso_name_full: String,
        iso_admin_languages: Vec<IsoLanguage>,
        un_region: String,
        currency: Currency,
        wb_region: WorldBankClass,
        wb_income_level: WorldBankClass,
        calling_code: String,
        country_flag_emoji: String,
        wikidata_id: String,
        geoname_id: i64,
        is_independent: bool,
    }
}

model! {
    /// One administrative or informative locality in a hierarchy.
    pub struct LocalityArea {
        name: String,
        description: String,
        iso_name: String,
        order: i64,
        admin_level: i64,
        iso_code: String,
        wikidata_id: String,
        geoname_id: i64,
        china_admin_code: String,
    }
}

model! {
    /// Ordered administrative and informative locality lists.
    pub struct LocalityInfo {
        administrative: Vec<LocalityArea>,
        informative: Vec<LocalityArea>,
    }
}

model! {
    /// United States FIPS place codes, when the locality is in the US.
    pub struct Fips {
        state: String,
        county: String,
        county_subdivision: String,
        place: String,
    }
}

response! {
    /// Time zone calculation.
    ///
    /// `raw()` is populated for time-zone endpoints. Nested under a geolocation
    /// or reverse-geocode response, use the parent `raw()`.
    pub struct TimezoneResponse {
        iana_time_id: String,
        display_name: String,
        effective_time_zone_full: String,
        effective_time_zone_short: String,
        utc_offset_seconds: i64,
        utc_offset: String,
        is_daylight_saving_time: bool,
        local_time: String,
        utc_time: String,
    }
}

model! {
    /// One vertex of a confidence-area polygon.
    pub struct GeoPoint {
        latitude: f64,
        longitude: f64,
    }
}

impl GeoPoint {
    /// A point with both coordinates set.
    pub fn new(latitude: f64, longitude: f64) -> Self {
        Self {
            latitude: Some(latitude),
            longitude: Some(longitude),
            extra: crate::models::Map::new(),
        }
    }
}

model! {
    /// An autonomous system, including registration and prefix totals.
    ///
    /// Shorter ASN objects leave the fields they do not return as `None`.
    pub struct Carrier {
        asn: String,
        asn_numeric: i64,
        organisation: String,
        name: String,
        registry: String,
        registered_country: String,
        registered_country_name: String,
        registration_date: String,
        registration_last_change: String,
        total_ipv4_addresses: i64,
        total_ipv4_prefixes: i64,
        total_ipv4_bogon_prefixes: i64,
        total_ipv6_prefixes: i64,
        total_ipv6_bogon_prefixes: i64,
        rank: i64,
        rank_text: String,
    }
}

model! {
    /// A short ASN reference used for peers, upstreams and via-carriers.
    pub struct AsnPeer {
        asn: String,
        asn_numeric: i64,
        organisation: String,
        name: String,
        registry: String,
        registered_country: String,
        registered_country_name: String,
        total_ipv4_addresses: i64,
        rank: i64,
        rank_text: String,
    }
}

response! {
    /// Hazard indicators for an IP address.
    ///
    /// `is_anycast` is part of the live response. It is nullable because older
    /// responses omit it.
    pub struct HazardReport {
        is_known_as_tor_server: bool,
        is_known_as_vpn: bool,
        is_known_as_proxy: bool,
        is_spamhaus_drop: bool,
        is_spamhaus_edrop: bool,
        is_spamhaus_asn_drop: bool,
        is_blacklisted_uceprotect: bool,
        is_blacklisted_blocklist_de: bool,
        is_known_as_mail_server: bool,
        mail_server_domain: String,
        is_known_as_public_router: bool,
        is_bogon: bool,
        is_unreachable: bool,
        hosting_likelihood: i64,
        is_hosting_asn: bool,
        is_cellular: bool,
        i_cloud_private_relay: bool,
        is_anycast: bool,
    }
}

model! {
    /// BGP network object nested under an IP geolocation response.
    pub struct Network {
        registry: String,
        registry_status: String,
        registered_country: String,
        registered_country_name: String,
        organisation: String,
        is_reachable_globally: bool,
        is_bogon: bool,
        bgp_prefix: String,
        bgp_prefix_network_address: String,
        bgp_prefix_last_address: String,
        /// Address count. IPv6 values can exceed 64 bits, so this is a `u128`.
        total_addresses: u128,
        carriers: Vec<Carrier>,
        via_carriers: Vec<AsnPeer>,
    }
}

model! {
    /// Locality portion of an IP geolocation response.
    pub struct Location {
        principal_subdivision: String,
        iso_principal_subdivision: String,
        iso_principal_subdivision_code: String,
        continent: String,
        continent_code: String,
        city: String,
        locality_name: String,
        postcode: String,
        latitude: f64,
        longitude: f64,
        plus_code: String,
        fips: Fips,
        csd_code: String,
        time_zone: TimezoneResponse,
        locality_info: LocalityInfo,
    }
}
