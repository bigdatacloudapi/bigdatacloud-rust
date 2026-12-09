//! Mocked HTTP coverage for all 26 keyed endpoints, plus errors and validation.

use bigdatacloud::confidence_area::split_into_polygons;
use bigdatacloud::models::{
    AsnPeer, Carrier, Country, GeoPoint, HazardReport, LocalityInfo, Location, Network,
};
use bigdatacloud::{Client, ErrorKind, EXAMPLE_ASN, EXAMPLE_CIDR, EXAMPLE_EMAIL, EXAMPLE_IP};
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;
use std::time::Duration;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

fn fixture(id: &str) -> String {
    let file = format!("{id}.json");
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(file);
    std::fs::read_to_string(&path).unwrap_or_else(|err| panic!("read {}: {err}", path.display()))
}

fn client_for(server: &MockServer) -> Client {
    Client::builder("test-key")
        .expect("builder")
        .base_url(server.uri())
        .max_retries(0)
        .timeout(Duration::from_secs(5))
        .build()
        .expect("client")
}

fn query_of(req: &Request) -> HashMap<String, String> {
    req.url
        .query_pairs()
        .map(|(key, value)| (key.into_owned(), value.into_owned()))
        .collect()
}

fn assert_transport(req: &Request) {
    let url = req.url.to_string();
    assert!(
        !url.contains("key="),
        "query must not carry the API key: {url}"
    );
    assert!(req
        .url
        .query()
        .map(|q| !q.split('&').any(|p| p == "key" || p.starts_with("key=")))
        .unwrap_or(true));
    let header = req
        .headers
        .get("x-bdc-key")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("");
    assert_eq!(header, "test-key");
    let accept = req
        .headers
        .get("accept")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("");
    assert!(accept.contains("application/json"), "{accept}");
    let agent = req
        .headers
        .get("user-agent")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("");
    assert!(
        agent.starts_with(&format!("bigdatacloud-rust/{}", bigdatacloud::VERSION)),
        "{agent}"
    );
    assert!(agent.contains("rustc"), "{agent}");
}

fn modelled(
    body: &str,
    typed: &impl Serialize,
    extra: &bigdatacloud::models::Map,
    raw: &serde_json::value::RawValue,
) {
    assert_eq!(extra.len(), 1, "top-level extras: {extra:?}");
    assert_eq!(
        extra.get("zzUnknownFutureField").and_then(Value::as_str),
        Some("kept-by-passthrough")
    );
    assert!(
        raw.get().contains("zzUnknownFutureField"),
        "raw lost the unknown field: {}",
        raw.get()
    );
    assert!(raw.get().contains("kept-by-passthrough"));
    let original: Value = serde_json::from_str(body).expect("fixture json");
    let encoded = serde_json::to_value(typed).expect("re-encode");
    assert_eq!(encoded, original);
}

fn empty_extra(extra: &bigdatacloud::models::Map, what: &str) {
    assert!(
        extra.is_empty(),
        "{what} kept undocumented fields: {extra:?}"
    );
}

fn assert_country(country: &Country) {
    empty_extra(
        &country.currency.as_ref().expect("currency").extra,
        "currency",
    );
    empty_extra(&country.wb_region.as_ref().expect("wb").extra, "wbRegion");
    empty_extra(
        &country.wb_income_level.as_ref().expect("income").extra,
        "wbIncomeLevel",
    );
    empty_extra(
        &country.iso_admin_languages.as_ref().expect("langs")[0].extra,
        "isoAdminLanguages",
    );
    assert_eq!(country.iso_alpha2.as_deref(), Some("example"));
    assert_eq!(country.is_independent, Some(false));
    assert_eq!(country.geoname_id, Some(1));
    assert!(
        country.extra.is_empty()
            || (country.extra.len() == 1 && country.extra.contains_key("zzUnknownFutureField")),
        "country extras: {:?}",
        country.extra
    );
}

fn assert_locality(info: &LocalityInfo) {
    empty_extra(&info.extra, "localityInfo");
    empty_extra(
        &info.administrative.as_ref().expect("admin")[0].extra,
        "administrative",
    );
    empty_extra(
        &info.informative.as_ref().expect("info")[0].extra,
        "informative",
    );
}

fn assert_location(location: &Location) {
    empty_extra(&location.extra, "location");
    empty_extra(&location.fips.as_ref().expect("fips").extra, "fips");
    let zone = location.time_zone.as_ref().expect("time zone");
    empty_extra(&zone.extra, "timeZone");
    assert_eq!(zone.effective_time_zone_short.as_deref(), Some("example"));
    assert_eq!(zone.utc_time.as_deref(), Some("example"));
    assert_locality(location.locality_info.as_ref().expect("locality"));
    assert_eq!(location.latitude, Some(1.5));
    assert_eq!(location.locality_name.as_deref(), Some("example"));
}

fn assert_carrier(carrier: &Carrier) {
    empty_extra(&carrier.extra, "carrier");
    assert_eq!(carrier.total_ipv4_bogon_prefixes, Some(1));
    assert_eq!(carrier.registration_date.as_deref(), Some("example"));
}

fn assert_peer(peer: &AsnPeer) {
    empty_extra(&peer.extra, "peer");
    assert_eq!(peer.rank_text.as_deref(), Some("example"));
}

fn assert_network(network: &Network) {
    empty_extra(&network.extra, "network");
    assert_carrier(&network.carriers.as_ref().expect("carriers")[0]);
    assert_peer(&network.via_carriers.as_ref().expect("via")[0]);
}

async fn mount_ok(server: &MockServer, endpoint: &str, body: &str) {
    Mock::given(method("GET"))
        .and(path(format!("/data/{endpoint}")))
        .and(header("x-bdc-key", "test-key"))
        .and(|req: &Request| {
            assert_transport(req);
            true
        })
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string(body)
                .insert_header("content-type", "application/json"),
        )
        .expect(1)
        .mount(server)
        .await;
}

async fn mount_checked(
    server: &MockServer,
    endpoint: &str,
    body: &str,
    check: impl Fn(&Request) -> bool + Send + Sync + 'static,
) {
    Mock::given(method("GET"))
        .and(path(format!("/data/{endpoint}")))
        .and(header("x-bdc-key", "test-key"))
        .and(move |req: &Request| {
            assert_transport(req);
            check(req)
        })
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string(body)
                .insert_header("content-type", "application/json"),
        )
        .expect(1)
        .mount(server)
        .await;
}

#[tokio::test(flavor = "current_thread")]
async fn ip_geolocation_round_trip() {
    let server = MockServer::start().await;
    let body = fixture("ip-geolocation");
    mount_checked(&server, "ip-geolocation", &body, |req| {
        let query = query_of(req);
        assert_eq!(query.get("ip").map(String::as_str), Some(EXAMPLE_IP));
        assert_eq!(
            query.get("localityLanguage").map(String::as_str),
            Some("en")
        );
        true
    })
    .await;
    let geo = client_for(&server)
        .ip_geolocation
        .get(Some(EXAMPLE_IP), "en")
        .await
        .expect("decode");
    modelled(&body, &geo, &geo.extra, geo.raw());
    assert_country(geo.country.as_ref().expect("country"));
    assert_location(geo.location.as_ref().expect("location"));
    assert_network(geo.network.as_ref().expect("network"));
    assert_eq!(geo.is_reachable_globally, Some(false));
}

#[tokio::test(flavor = "current_thread")]
async fn ip_geolocation_omits_unset_parameters() {
    let server = MockServer::start().await;
    let body = fixture("ip-geolocation");
    mount_checked(&server, "ip-geolocation", &body, |req| {
        let query = query_of(req);
        assert!(!query.contains_key("ip"));
        assert!(!query.contains_key("localityLanguage"));
        assert!(req.url.query().is_none() || query.is_empty());
        true
    })
    .await;
    client_for(&server)
        .ip_geolocation
        .get(None, "")
        .await
        .expect("decode");
}

#[tokio::test(flavor = "current_thread")]
async fn ip_geolocation_full_and_confidence_round_trip() {
    let server = MockServer::start().await;
    let full = fixture("ip-geolocation-full");
    let confidence = fixture("ip-geolocation-with-confidence");
    mount_ok(&server, "ip-geolocation-full", &full).await;
    mount_ok(&server, "ip-geolocation-with-confidence", &confidence).await;
    let client = client_for(&server);
    let full_geo = client
        .ip_geolocation
        .get_full(Some(EXAMPLE_IP), "en")
        .await
        .expect("full");
    modelled(&full, &full_geo, &full_geo.extra, full_geo.raw());
    assert_country(full_geo.country.as_ref().expect("country"));
    assert_location(full_geo.location.as_ref().expect("location"));
    assert_network(full_geo.network.as_ref().expect("network"));
    let hazard = full_geo.hazard_report.as_ref().expect("hazard");
    empty_extra(&hazard.extra, "hazardReport");
    assert_eq!(hazard.is_anycast, Some(false));
    assert_eq!(hazard.i_cloud_private_relay, Some(false));
    assert_eq!(hazard.is_known_as_mail_server, Some(false));
    empty_extra(
        &full_geo.confidence_area.as_ref().expect("area")[0].extra,
        "confidenceArea",
    );
    assert_eq!(full_geo.deployment_extent_km, Some(1));

    let with_area = client
        .ip_geolocation
        .get_with_confidence_area(None, "en")
        .await
        .expect("confidence");
    modelled(&confidence, &with_area, &with_area.extra, with_area.raw());
    assert_eq!(with_area.deployment_extent_km, Some(1));
    assert_eq!(with_area.confidence.as_deref(), Some("example"));
}

#[tokio::test(flavor = "current_thread")]
async fn country_endpoints_round_trip() {
    let server = MockServer::start().await;
    let by_ip = fixture("country-by-ip");
    let info = fixture("country-info");
    mount_checked(&server, "country-by-ip", &by_ip, |req| {
        assert!(!query_of(req).contains_key("code"));
        true
    })
    .await;
    mount_checked(&server, "country-info", &info, |req| {
        let query = query_of(req);
        assert_eq!(query.get("code").map(String::as_str), Some("AU"));
        assert!(!query.contains_key("localityLanguage"));
        true
    })
    .await;
    let client = client_for(&server);
    let by_ip_body = client
        .ip_geolocation
        .get_country_by_ip(Some(EXAMPLE_IP), "en")
        .await
        .expect("country by ip");
    modelled(&by_ip, &by_ip_body, &by_ip_body.extra, by_ip_body.raw());
    assert_country(by_ip_body.country.as_ref().expect("country"));

    let country = client
        .ip_geolocation
        .get_country_info("AU", "")
        .await
        .expect("country info");
    modelled(&info, &country, &country.extra, country.raw());
    assert_country(&country);
}

#[tokio::test(flavor = "current_thread")]
async fn hazard_user_risk_asn_and_network_round_trip() {
    let server = MockServer::start().await;
    let hazard = fixture("hazard-report");
    let risk = fixture("user-risk");
    let asn = fixture("asn-info");
    let network = fixture("network-by-ip");
    mount_checked(&server, "hazard-report", &hazard, |req| {
        assert!(query_of(req).is_empty());
        true
    })
    .await;
    mount_ok(&server, "user-risk", &risk).await;
    mount_checked(&server, "asn-info", &asn, |req| {
        let query = query_of(req);
        assert_eq!(query.get("asn").map(String::as_str), Some(EXAMPLE_ASN));
        assert_eq!(
            query.get("localityLanguage").map(String::as_str),
            Some("en")
        );
        true
    })
    .await;
    mount_checked(&server, "network-by-ip", &network, |req| {
        assert!(!query_of(req).contains_key("ip"));
        true
    })
    .await;
    let client = client_for(&server);
    let report = client
        .ip_geolocation
        .get_hazard_report(None)
        .await
        .expect("hazard");
    modelled(&hazard, &report, &report.extra, report.raw());
    assert_eq!(report.is_anycast, Some(false));
    assert_eq!(report.mail_server_domain.as_deref(), Some("example"));
    assert_eq!(report.hosting_likelihood, Some(1));

    let risk_body = client
        .ip_geolocation
        .get_user_risk(Some(EXAMPLE_IP))
        .await
        .expect("risk");
    modelled(&risk, &risk_body, &risk_body.extra, risk_body.raw());
    assert_eq!(risk_body.risk.as_deref(), Some("example"));

    let asn_body = client
        .ip_geolocation
        .get_asn_info(EXAMPLE_ASN, "en")
        .await
        .expect("asn");
    modelled(&asn, &asn_body, &asn_body.extra, asn_body.raw());
    assert_eq!(asn_body.total_ipv6_bogon_prefixes, Some(1));
    assert_eq!(
        asn_body.registration_last_change.as_deref(),
        Some("example")
    );

    let network_body = client
        .ip_geolocation
        .get_network_by_ip(None, "")
        .await
        .expect("network");
    modelled(
        &network,
        &network_body,
        &network_body.extra,
        network_body.raw(),
    );
    assert_carrier(&network_body.carriers.as_ref().expect("carriers")[0]);
    assert_peer(&network_body.via_carriers.as_ref().expect("via")[0]);
}

#[tokio::test(flavor = "current_thread")]
async fn hazard_nulls_stay_null() {
    let server = MockServer::start().await;
    let body = r#"{"isKnownAsTorServer":null,"hostingLikelihood":null,"isAnycast":null,"zzUnknownFutureField":"kept-by-passthrough"}"#;
    mount_ok(&server, "hazard-report", body).await;
    let report = client_for(&server)
        .ip_geolocation
        .get_hazard_report(Some(EXAMPLE_IP))
        .await
        .expect("hazard");
    assert_eq!(report.is_known_as_tor_server, None);
    assert_eq!(report.hosting_likelihood, None);
    assert_eq!(report.is_anycast, None);
    assert_eq!(report.is_known_as_vpn, None);
    assert_ne!(report.is_known_as_vpn, Some(false));
    let _typed: HazardReport = report;
}

#[tokio::test(flavor = "current_thread")]
async fn time_zone_and_user_agent_round_trip() {
    let server = MockServer::start().await;
    let by_ip = fixture("timezone-by-ip");
    let by_id = fixture("timezone-info");
    let agent = fixture("user-agent-info");
    mount_checked(&server, "timezone-by-ip", &by_ip, |req| {
        let query = query_of(req);
        assert_eq!(query.get("ip").map(String::as_str), Some(EXAMPLE_IP));
        assert_eq!(
            query.get("utcReference").map(String::as_str),
            Some("1700000000")
        );
        true
    })
    .await;
    mount_checked(&server, "timezone-info", &by_id, |req| {
        let query = query_of(req);
        assert_eq!(
            query.get("timeZoneId").map(String::as_str),
            Some("Australia/Sydney")
        );
        assert!(!query.contains_key("utcReference"));
        true
    })
    .await;
    mount_checked(&server, "user-agent-info", &agent, |req| {
        assert_eq!(
            query_of(req).get("userAgentRaw").map(String::as_str),
            Some("ExampleAgent/1.0")
        );
        true
    })
    .await;
    let client = client_for(&server);
    let zone = client
        .ip_geolocation
        .get_timezone_by_ip(Some(EXAMPLE_IP), Some(1_700_000_000))
        .await
        .expect("tz ip");
    modelled(&by_ip, &zone, &zone.extra, zone.raw());
    assert_eq!(zone.effective_time_zone_full.as_deref(), Some("example"));
    let zone = client
        .ip_geolocation
        .get_timezone_by_iana_id("Australia/Sydney", None)
        .await
        .expect("tz id");
    modelled(&by_id, &zone, &zone.extra, zone.raw());
    let parsed = client
        .ip_geolocation
        .parse_user_agent("ExampleAgent/1.0")
        .await
        .expect("ua");
    modelled(&agent, &parsed, &parsed.extra, parsed.raw());
    assert_eq!(parsed.version_major.as_deref(), Some("example"));
    assert_eq!(parsed.family.as_deref(), Some("example"));
    assert_eq!(parsed.is_spider, Some(false));
}

#[tokio::test(flavor = "current_thread")]
async fn network_engineering_round_trip() {
    let server = MockServer::start().await;
    let full = fixture("asn-info-full");
    let receiving = fixture("asn-info-receiving-from");
    let transit = fixture("asn-info-transit-to");
    let ranks = fixture("asn-rank-list");
    let prefixes = fixture("prefixes-list");
    let stats = fixture("address-space-stats-ipv4");
    let cidr = fixture("network-by-cidr");
    let tor = fixture("tor-exit-nodes-list");
    mount_checked(&server, "asn-info-full", &full, |req| {
        let query = query_of(req);
        assert_eq!(query.get("asn").map(String::as_str), Some(EXAMPLE_ASN));
        assert_eq!(query.get("peersCap").map(String::as_str), Some("10"));
        assert!(!query.contains_key("localityLanguage"));
        true
    })
    .await;
    mount_checked(&server, "asn-info-receiving-from", &receiving, |req| {
        let query = query_of(req);
        assert_eq!(query.get("batchSize").map(String::as_str), Some("10"));
        assert_eq!(query.get("offset").map(String::as_str), Some("0"));
        true
    })
    .await;
    mount_checked(&server, "asn-info-transit-to", &transit, |req| {
        let query = query_of(req);
        assert_eq!(query.get("batchSize").map(String::as_str), Some("5"));
        assert_eq!(query.get("offset").map(String::as_str), Some("15"));
        assert_eq!(
            query.get("localityLanguage").map(String::as_str),
            Some("en")
        );
        true
    })
    .await;
    mount_checked(&server, "asn-rank-list", &ranks, |req| {
        let query = query_of(req);
        assert_eq!(query.get("sort").map(String::as_str), Some("asn"));
        assert_eq!(query.get("order").map(String::as_str), Some("desc"));
        assert!(!query.contains_key("batchSize"));
        true
    })
    .await;
    mount_checked(&server, "prefixes-list", &prefixes, |req| {
        let query = query_of(req);
        assert_eq!(query.get("isv4").map(String::as_str), Some("false"));
        assert_eq!(query.get("bogonsOnly").map(String::as_str), Some("true"));
        assert_eq!(query.get("asn").map(String::as_str), Some(EXAMPLE_ASN));
        assert!(!query.contains_key("offset"));
        true
    })
    .await;
    mount_checked(&server, "address-space-stats-ipv4", &stats, |req| {
        assert!(query_of(req).is_empty());
        true
    })
    .await;
    mount_checked(&server, "network-by-cidr", &cidr, |req| {
        let query = query_of(req);
        assert_eq!(query.get("cidr").map(String::as_str), Some(EXAMPLE_CIDR));
        assert_eq!(query.get("depthLimit").map(String::as_str), Some("2"));
        assert_eq!(
            query.get("subnetsBatchSize").map(String::as_str),
            Some("20")
        );
        assert_eq!(query.get("subnetsOffset").map(String::as_str), Some("0"));
        assert!(!query.contains_key("localityLanguage"));
        true
    })
    .await;
    mount_checked(&server, "tor-exit-nodes-list", &tor, |req| {
        query_of(req).is_empty()
    })
    .await;

    let client = client_for(&server);
    let full_body = client
        .network_engineering
        .get_asn_info_full(EXAMPLE_ASN, "", Some(10))
        .await
        .expect("asn full");
    modelled(&full, &full_body, &full_body.extra, full_body.raw());
    assert_peer(&full_body.receiving_from.as_ref().expect("up")[0]);
    assert_peer(&full_body.transit_to.as_ref().expect("down")[0]);
    empty_extra(
        &full_body.confidence_area.as_ref().expect("area")[0].extra,
        "asn confidence",
    );

    let page = client
        .network_engineering
        .get_receiving_from(EXAMPLE_ASN, None, None, "")
        .await
        .expect("receiving");
    modelled(&receiving, &page, &page.extra, page.raw());
    assert_eq!(page.total_receiving_from, Some(1));

    let page = client
        .network_engineering
        .get_transit_to(EXAMPLE_ASN, Some(5), Some(15), "en")
        .await
        .expect("transit");
    modelled(&transit, &page, &page.extra, page.raw());

    let query = bigdatacloud::AsnRankQuery {
        sort: Some("asn"),
        order: Some("desc"),
        ..Default::default()
    };
    let ranks_body = client
        .network_engineering
        .get_asn_rank_list(Some(&query))
        .await
        .expect("ranks");
    modelled(&ranks, &ranks_body, &ranks_body.extra, ranks_body.raw());
    assert_peer(&ranks_body.asns.as_ref().expect("asns")[0]);

    let query = bigdatacloud::BgpPrefixQuery {
        asn: Some(EXAMPLE_ASN),
        ipv4: Some(false),
        bogons_only: Some(true),
        ..Default::default()
    };
    let prefixes_body = client
        .network_engineering
        .get_bgp_prefixes(Some(&query))
        .await
        .expect("prefixes");
    modelled(
        &prefixes,
        &prefixes_body,
        &prefixes_body.extra,
        prefixes_body.raw(),
    );
    let prefix = &prefixes_body.prefixes.as_ref().expect("prefixes")[0];
    empty_extra(&prefix.extra, "prefix");
    assert_eq!(prefix.is_announced, Some(false));
    assert_peer(&prefix.carriers.as_ref().expect("carriers")[0]);

    let stats_body = client
        .network_engineering
        .get_address_space_stats_ipv4()
        .await
        .expect("stats");
    modelled(&stats, &stats_body, &stats_body.extra, stats_body.raw());
    let bucket = &stats_body.distribution.as_ref().expect("distribution")[0];
    empty_extra(&bucket.extra, "distribution");
    empty_extra(&bucket.rirs.as_ref().expect("rirs")[0].extra, "rirs");
    assert_eq!(stats_body.bgp_data_time_stamp.as_deref(), Some("example"));

    let query = bigdatacloud::NetworkByCidrQuery {
        depth_limit: Some(2),
        subnets_batch_size: Some(20),
        subnets_offset: Some(0),
        ..Default::default()
    };
    let cidr_body = client
        .network_engineering
        .get_networks_by_cidr(EXAMPLE_CIDR, Some(&query))
        .await
        .expect("cidr");
    modelled(&cidr, &cidr_body, &cidr_body.extra, cidr_body.raw());
    let row = &cidr_body.networks.as_ref().expect("networks")[0];
    empty_extra(&row.extra, "cidr network");
    assert_eq!(row.network_type.as_deref(), Some("example"));
    assert_eq!(row.deep_count, Some(1));
    assert_carrier(&row.carriers.as_ref().expect("carriers")[0]);
    assert_peer(&row.via_carriers.as_ref().expect("via")[0]);
    let detail = cidr_body.network.as_ref().expect("network");
    empty_extra(&detail.extra, "cidr detail");
    empty_extra(
        &detail.subnets.as_ref().expect("subnets")[0].extra,
        "subnet",
    );
    assert_eq!(
        detail.subnets.as_ref().unwrap()[0].start_address.as_deref(),
        Some("example")
    );

    let tor_body = client
        .network_engineering
        .get_tor_exit_nodes(None)
        .await
        .expect("tor");
    modelled(&tor, &tor_body, &tor_body.extra, tor_body.raw());
    let node = &tor_body.nodes.as_ref().expect("nodes")[0];
    empty_extra(&node.extra, "tor node");
    assert_carrier(&node.carriers.as_ref().expect("carriers")[0]);
}

#[tokio::test(flavor = "current_thread")]
async fn verification_and_reverse_geocoding_round_trip() {
    let server = MockServer::start().await;
    let email = fixture("email-verify");
    let phone = fixture("phone-number-validate");
    let phone_ip = fixture("phone-number-validate-by-ip");
    let place = fixture("reverse-geocode");
    let place_tz = fixture("reverse-geocode-with-timezone");
    let zone = fixture("timezone-by-location");
    mount_checked(&server, "email-verify", &email, |req| {
        assert_eq!(
            query_of(req).get("emailAddress").map(String::as_str),
            Some(EXAMPLE_EMAIL)
        );
        true
    })
    .await;
    mount_checked(&server, "phone-number-validate", &phone, |req| {
        let query = query_of(req);
        assert_eq!(
            query.get("number").map(String::as_str),
            Some(bigdatacloud::EXAMPLE_PHONE)
        );
        assert_eq!(
            query.get("countryCode").map(String::as_str),
            Some(bigdatacloud::EXAMPLE_PHONE_COUNTRY)
        );
        assert_eq!(
            query.get("localityLanguage").map(String::as_str),
            Some("en")
        );
        true
    })
    .await;
    mount_checked(&server, "phone-number-validate-by-ip", &phone_ip, |req| {
        let query = query_of(req);
        assert_eq!(
            query.get("number").map(String::as_str),
            Some(bigdatacloud::EXAMPLE_PHONE)
        );
        assert!(!query.contains_key("ip"));
        assert!(!query.contains_key("localityLanguage"));
        assert!(!query.contains_key("countryCode"));
        true
    })
    .await;
    mount_checked(&server, "reverse-geocode", &place, |req| {
        let query = query_of(req);
        assert!(query.contains_key("latitude"));
        assert!(query.contains_key("longitude"));
        assert_eq!(
            query.get("localityLanguage").map(String::as_str),
            Some("en")
        );
        true
    })
    .await;
    mount_ok(&server, "reverse-geocode-with-timezone", &place_tz).await;
    mount_checked(&server, "timezone-by-location", &zone, |req| {
        let query = query_of(req);
        assert_eq!(query.get("utcReference").map(String::as_str), Some("0"));
        assert!(!query.contains_key("localityLanguage"));
        true
    })
    .await;

    let client = client_for(&server);
    let email_body = client
        .verification
        .verify_email(EXAMPLE_EMAIL)
        .await
        .expect("email");
    modelled(&email, &email_body, &email_body.extra, email_body.raw());
    assert_eq!(email_body.is_disposable, Some(false));
    assert_eq!(email_body.is_syntax_valid, Some(false));

    let phone_body = client
        .verification
        .validate_phone(
            bigdatacloud::EXAMPLE_PHONE,
            bigdatacloud::EXAMPLE_PHONE_COUNTRY,
            Some("en"),
        )
        .await
        .expect("phone");
    modelled(&phone, &phone_body, &phone_body.extra, phone_body.raw());
    assert_country(phone_body.country.as_ref().expect("country"));
    assert_eq!(phone_body.e164_format.as_deref(), Some("example"));

    let phone_body = client
        .verification
        .validate_phone_by_ip(bigdatacloud::EXAMPLE_PHONE, None, None)
        .await
        .expect("phone ip");
    modelled(&phone_ip, &phone_body, &phone_body.extra, phone_body.raw());

    let place_body = client
        .reverse_geocoding
        .reverse_geocode(
            bigdatacloud::EXAMPLE_LATITUDE,
            bigdatacloud::EXAMPLE_LONGITUDE,
            "en",
        )
        .await
        .expect("reverse");
    modelled(&place, &place_body, &place_body.extra, place_body.raw());
    empty_extra(&place_body.fips.as_ref().expect("fips").extra, "fips");
    assert_locality(place_body.locality_info.as_ref().expect("locality"));
    assert_eq!(
        place_body.principal_subdivision_code.as_deref(),
        Some("example")
    );

    let place_body = client
        .reverse_geocoding
        .reverse_geocode_with_timezone(-34.93129, 138.59669, "en")
        .await
        .expect("reverse tz");
    modelled(&place_tz, &place_body, &place_body.extra, place_body.raw());
    empty_extra(
        &place_body.time_zone.as_ref().expect("tz").extra,
        "reverse time zone",
    );

    let zone_body = client
        .reverse_geocoding
        .get_timezone_by_location(
            bigdatacloud::EXAMPLE_LATITUDE,
            bigdatacloud::EXAMPLE_LONGITUDE,
            Some(0),
        )
        .await
        .expect("tz location");
    modelled(&zone, &zone_body, &zone_body.extra, zone_body.raw());
}

#[tokio::test(flavor = "current_thread")]
async fn error_kinds_and_retry() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/data/ip-geolocation"))
        .and(header("x-bdc-key", "test-key"))
        .respond_with(ResponseTemplate::new(403).set_body_string(
            r#"{"status":403,"description":"access denied or your quota limit has been exceeded"}"#,
        ))
        .expect(1)
        .mount(&server)
        .await;
    let client = Client::builder("test-key")
        .unwrap()
        .base_url(server.uri())
        .max_retries(2)
        .build()
        .unwrap();
    let err = client
        .ip_geolocation
        .get(Some(EXAMPLE_IP), "en")
        .await
        .expect_err("403");
    assert_eq!(err.kind(), ErrorKind::InvalidKey);
    assert_eq!(err.status(), Some(403));
    assert!(err.endpoint().contains("/data/ip-geolocation"));
    assert!(!err.to_string().contains("test-key"));
    assert!(!err.body().contains("test-key"));
    server.verify().await;

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/data/user-risk"))
        .respond_with(ResponseTemplate::new(403).set_body_string(
            r#"{"status":403,"description":"the maximum allowed amount of monthly api requests has been reached. please try again after Thu, 01 Jan 2027 00:00:00 GMT"}"#,
        ))
        .expect(1)
        .mount(&server)
        .await;
    let err = client_for(&server)
        .ip_geolocation
        .get_user_risk(None)
        .await
        .expect_err("quota");
    assert_eq!(err.kind(), ErrorKind::QuotaExceeded);

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/data/hazard-report"))
        .respond_with(
            ResponseTemplate::new(403)
                .set_body_string(r#"{"status":403,"description":"forbidden"}"#),
        )
        .mount(&server)
        .await;
    let err = client_for(&server)
        .ip_geolocation
        .get_hazard_report(None)
        .await
        .expect_err("denied");
    assert_eq!(err.kind(), ErrorKind::AccessDenied);

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/data/asn-info"))
        .respond_with(
            ResponseTemplate::new(404)
                .set_body_string(r#"{"status":404,"description":"found no valid entry"}"#),
        )
        .expect(1)
        .mount(&server)
        .await;
    let err = client_for(&server)
        .ip_geolocation
        .get_asn_info(EXAMPLE_ASN, "en")
        .await
        .expect_err("404");
    assert_eq!(err.kind(), ErrorKind::NotFound);

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/data/country-info"))
        .respond_with(
            ResponseTemplate::new(400)
                .set_body_string(r#"{"status":400,"description":"bad request"}"#),
        )
        .expect(1)
        .mount(&server)
        .await;
    let err = client_for(&server)
        .ip_geolocation
        .get_country_info("AU", "en")
        .await
        .expect_err("400");
    assert_eq!(err.kind(), ErrorKind::InvalidRequest);

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/data/network-by-ip"))
        .respond_with(ResponseTemplate::new(405).set_body_string(
            r#"{"status":405,"description":"The requested IP address is not valid"}"#,
        ))
        .expect(1)
        .mount(&server)
        .await;
    let err = client_for(&server)
        .ip_geolocation
        .get_network_by_ip(Some(EXAMPLE_IP), "en")
        .await
        .expect_err("405");
    assert_eq!(err.kind(), ErrorKind::InvalidRequest);

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/data/timezone-by-location"))
        .respond_with(
            ResponseTemplate::new(401)
                .set_body_string(r#"{"status":401,"description":"invalid coordinates"}"#),
        )
        .expect(1)
        .mount(&server)
        .await;
    let err = client_for(&server)
        .reverse_geocoding
        .get_timezone_by_location(0.0, 0.0, None)
        .await
        .expect_err("401");
    assert_eq!(err.kind(), ErrorKind::InvalidRequest);
    assert_eq!(err.status(), Some(401));

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/data/hazard-report"))
        .respond_with(ResponseTemplate::new(200).set_body_string("not-json"))
        .expect(1)
        .mount(&server)
        .await;
    let err = client_for(&server)
        .ip_geolocation
        .get_hazard_report(None)
        .await
        .expect_err("non-json");
    assert_eq!(err.kind(), ErrorKind::Server);
    assert_eq!(err.status(), Some(200));

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/data/user-risk"))
        .respond_with(
            ResponseTemplate::new(200).set_body_string(r#"{"risk":1,"zzUnknownFutureField":1}"#),
        )
        .expect(1)
        .mount(&server)
        .await;
    let err = client_for(&server)
        .ip_geolocation
        .get_user_risk(None)
        .await
        .expect_err("wrong json shape");
    assert_eq!(err.kind(), ErrorKind::Server);

    let server = MockServer::start().await;
    let ok = fixture("user-risk");
    Mock::given(method("GET"))
        .and(path("/data/user-risk"))
        .respond_with(
            ResponseTemplate::new(500)
                .set_body_string(r#"{"status":500,"description":"server error, retry"}"#),
        )
        .up_to_n_times(2)
        .expect(2)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/data/user-risk"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string(&ok)
                .insert_header("content-type", "application/json"),
        )
        .expect(1)
        .mount(&server)
        .await;
    let client = Client::builder("test-key")
        .unwrap()
        .base_url(server.uri())
        .max_retries(2)
        .build()
        .unwrap();
    let risk = client
        .ip_geolocation
        .get_user_risk(None)
        .await
        .expect("retried");
    assert_eq!(risk.risk.as_deref(), Some("example"));
    server.verify().await;

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/data/user-risk"))
        .respond_with(ResponseTemplate::new(502).set_body_string("upstream"))
        .expect(2)
        .mount(&server)
        .await;
    let client = Client::builder("test-key")
        .unwrap()
        .base_url(server.uri())
        .max_retries(1)
        .build()
        .unwrap();
    let err = client
        .ip_geolocation
        .get_user_risk(None)
        .await
        .expect_err("502");
    assert_eq!(err.kind(), ErrorKind::Server);
    assert_eq!(err.status(), Some(502));
    server.verify().await;
}

#[tokio::test(flavor = "current_thread")]
async fn network_failure_is_network_kind_and_hides_the_key() {
    let client = Client::builder("test-key-secret")
        .unwrap()
        .base_url("http://127.0.0.1:1")
        .max_retries(0)
        .timeout(Duration::from_secs(2))
        .build()
        .unwrap();
    let err = client
        .ip_geolocation
        .get_hazard_report(None)
        .await
        .expect_err("connect");
    assert_eq!(err.kind(), ErrorKind::Network);
    let rendered = format!("{err} {err:?}");
    assert!(!rendered.contains("test-key-secret"));
    if let Some(source) = std::error::Error::source(&err) {
        assert!(!source.to_string().contains("test-key-secret"));
    }
}

#[tokio::test(flavor = "current_thread")]
async fn response_body_that_echoes_the_key_is_scrubbed() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/data/user-risk"))
        .respond_with(
            ResponseTemplate::new(403).set_body_string(
                r#"{"status":403,"description":"invalid api key test-key-secret"}"#,
            ),
        )
        .mount(&server)
        .await;
    let client = Client::builder("test-key-secret")
        .unwrap()
        .base_url(server.uri())
        .max_retries(0)
        .build()
        .unwrap();
    let err = client
        .ip_geolocation
        .get_user_risk(None)
        .await
        .expect_err("403");
    assert!(!err.to_string().contains("test-key-secret"));
    assert!(!err.body().contains("test-key-secret"));
    assert!(!format!("{err:?}").contains("test-key-secret"));
    assert_eq!(err.description(), Some("invalid api key [redacted]"));
    if let Some(source) = std::error::Error::source(&err) {
        assert!(!source.to_string().contains("test-key-secret"));
    }
}

#[tokio::test(flavor = "current_thread")]
async fn client_side_validation_does_not_send() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(500))
        .expect(0)
        .mount(&server)
        .await;
    let client = client_for(&server);
    for err in [
        client
            .ip_geolocation
            .get_asn_info("  ", "en")
            .await
            .expect_err("asn"),
        client
            .ip_geolocation
            .get_country_info("", "en")
            .await
            .expect_err("code"),
        client
            .ip_geolocation
            .get_timezone_by_iana_id("", None)
            .await
            .expect_err("tz"),
        client
            .ip_geolocation
            .parse_user_agent(" ")
            .await
            .expect_err("ua"),
        client
            .verification
            .verify_email("")
            .await
            .expect_err("email"),
        client
            .verification
            .validate_phone("", bigdatacloud::EXAMPLE_PHONE_COUNTRY, None)
            .await
            .expect_err("number"),
        client
            .verification
            .validate_phone(bigdatacloud::EXAMPLE_PHONE, "", None)
            .await
            .expect_err("country"),
        client
            .network_engineering
            .get_networks_by_cidr("  ", None)
            .await
            .expect_err("cidr"),
        client
            .network_engineering
            .get_receiving_from(EXAMPLE_ASN, Some(51), None, "")
            .await
            .expect_err("batch"),
        client
            .network_engineering
            .get_asn_info_full(EXAMPLE_ASN, "", Some(51))
            .await
            .expect_err("peers"),
        client
            .network_engineering
            .get_bgp_prefixes(Some(&bigdatacloud::BgpPrefixQuery {
                batch_size: Some(1001),
                ..Default::default()
            }))
            .await
            .expect_err("prefix batch"),
        client
            .network_engineering
            .get_networks_by_cidr(
                EXAMPLE_CIDR,
                Some(&bigdatacloud::NetworkByCidrQuery {
                    subnets_batch_size: Some(21),
                    ..Default::default()
                }),
            )
            .await
            .expect_err("subnets"),
        client
            .network_engineering
            .get_networks_by_cidr(
                EXAMPLE_CIDR,
                Some(&bigdatacloud::NetworkByCidrQuery {
                    depth_limit: Some(0),
                    ..Default::default()
                }),
            )
            .await
            .expect_err("depth"),
        client
            .reverse_geocoding
            .reverse_geocode(90.1, 0.0, "en")
            .await
            .expect_err("lat"),
        client
            .reverse_geocoding
            .reverse_geocode(0.0, -180.1, "en")
            .await
            .expect_err("lon"),
    ] {
        assert_eq!(err.kind(), ErrorKind::Configuration, "{err}");
    }
    server.verify().await;

    let edges = MockServer::start().await;
    let body = fixture("reverse-geocode");
    mount_ok(&edges, "reverse-geocode", &body).await;
    client_for(&edges)
        .reverse_geocoding
        .reverse_geocode(90.0, -180.0, "en")
        .await
        .expect("edges");
}

#[test]
fn configuration_rejects_an_empty_key_and_debug_hides_it() {
    let err = Client::new("").expect_err("empty");
    assert_eq!(err.kind(), ErrorKind::Configuration);
    let err = Client::new("   ").expect_err("blank");
    assert_eq!(err.kind(), ErrorKind::Configuration);
    let err = Client::new("bad\nkey").expect_err("newline");
    assert_eq!(err.kind(), ErrorKind::Configuration);
    assert!(!err.to_string().contains("bad"));
    let err = Client::new("bad key").expect_err("space");
    assert_eq!(err.kind(), ErrorKind::Configuration);
    assert!(!format!("{err} {err:?}").contains("bad key"));
    let err = Client::builder("test-key")
        .unwrap()
        .base_url("http://example.com")
        .build()
        .expect_err("https");
    assert_eq!(err.kind(), ErrorKind::Configuration);
    assert!(Client::builder("test-key")
        .unwrap()
        .base_url("http://127.0.0.1:9")
        .build()
        .is_ok());
    assert!(Client::builder("test-key")
        .unwrap()
        .base_url("http://localhost:9")
        .build()
        .is_ok());
    assert!(Client::builder("test-key")
        .unwrap()
        .base_url("http://[::1]:9")
        .build()
        .is_ok());
    let client = Client::new("super-secret-key").expect("client");
    let rendered = format!("{client:?}");
    assert!(!rendered.contains("super-secret-key"));
    let builder = Client::builder("super-secret-key").expect("builder");
    assert!(!format!("{builder:?}").contains("super-secret-key"));
    if std::env::var("BIGDATACLOUD_API_KEY").is_err() {
        let err = Client::from_environment().expect_err("env");
        assert_eq!(err.kind(), ErrorKind::Configuration);
        assert!(err.to_string().contains("BIGDATACLOUD_API_KEY"));
    }
}

#[test]
fn confidence_area_splits_rings_and_version_is_semver() {
    assert!(split_into_polygons(&[]).is_empty());
    let mut points = Vec::new();
    for polygon in 0..3 {
        let base = f64::from(polygon * 10);
        points.push(GeoPoint::new(base, 0.0));
        points.push(GeoPoint::new(base, 1.0));
        points.push(GeoPoint::new(base + 1.0, 1.0));
        points.push(GeoPoint::new(base, 0.0));
    }
    let rings = split_into_polygons(&points);
    assert_eq!(rings.len(), 3);
    for ring in &rings {
        assert_eq!(ring.len(), 4);
    }
    let trailing = vec![
        GeoPoint::new(0.0, 0.0),
        GeoPoint::new(0.0, 1.0),
        GeoPoint::new(1.0, 1.0),
        GeoPoint::new(0.0, 0.0),
        GeoPoint::new(5.0, 5.0),
        GeoPoint::new(5.0, 6.0),
        GeoPoint::new(6.0, 6.0),
    ];
    assert_eq!(split_into_polygons(&trailing).len(), 2);

    let parts: Vec<&str> = bigdatacloud::VERSION.split('.').collect();
    assert_eq!(parts.len(), 3);
    assert_eq!(bigdatacloud::VERSION, "2.0.0");
    assert_eq!(EXAMPLE_IP, "54.91.86.70");
}

const IPV6_ADDRESSES: u128 = 4_835_703_278_458_516_698_824_704;
const IPV6_PREFIX: u128 = 39_614_081_257_132_168_796_771_975_168;

#[tokio::test(flavor = "current_thread")]
async fn ipv6_address_counts_survive_as_exact_integers() {
    let server = MockServer::start().await;
    let body = fixture("ipv6-with-confidence");
    Mock::given(method("GET"))
        .and(path("/data/ip-geolocation-with-confidence"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string(&body)
                .insert_header("content-type", "application/json"),
        )
        .mount(&server)
        .await;
    let geo = client_for(&server)
        .ip_geolocation
        .get_with_confidence_area(Some("2001:db8::1"), "en")
        .await
        .expect("ipv6 confidence");
    let total = geo
        .network
        .as_ref()
        .and_then(|network| network.total_addresses);
    assert_eq!(total, Some(IPV6_ADDRESSES));
    assert_ne!(total, Some(0));
    assert!(geo.raw().to_string().contains("4835703278458516698824704"));

    let server = MockServer::start().await;
    let body = fixture("ipv6-network-by-cidr");
    Mock::given(method("GET"))
        .and(path("/data/network-by-cidr"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string(&body)
                .insert_header("content-type", "application/json"),
        )
        .mount(&server)
        .await;
    let cidr = client_for(&server)
        .network_engineering
        .get_networks_by_cidr("2001:db8::/32", None)
        .await
        .expect("ipv6 cidr");
    let networks = cidr.networks.as_ref().expect("networks");
    assert_eq!(networks[0].total_announced, Some(IPV6_PREFIX));
    assert_eq!(networks[0].size, Some(IPV6_PREFIX));
    assert_eq!(networks[1].total_addresses, Some(IPV6_PREFIX));
    assert_ne!(networks[0].total_announced, Some(0));
    assert!(cidr
        .raw()
        .to_string()
        .contains("39614081257132168796771975168"));
}

fn client_with_default_retries(server: &MockServer) -> Client {
    Client::builder("test-key")
        .expect("builder")
        .base_url(server.uri())
        .timeout(Duration::from_secs(5))
        .build()
        .expect("client")
}

#[tokio::test(flavor = "current_thread")]
async fn default_retries_cover_any_5xx_and_not_429() {
    for status in [500u16, 501, 520] {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/data/user-risk"))
            .respond_with(ResponseTemplate::new(status).set_body_string("upstream"))
            .expect(3)
            .mount(&server)
            .await;
        let err = client_with_default_retries(&server)
            .ip_geolocation
            .get_user_risk(None)
            .await
            .expect_err("5xx");
        assert_eq!(err.kind(), ErrorKind::Server, "{status}");
        assert_eq!(err.status(), Some(status));
        server.verify().await;
    }

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/data/user-risk"))
        .respond_with(ResponseTemplate::new(429).set_body_string("slow down"))
        .expect(1)
        .mount(&server)
        .await;
    let err = client_with_default_retries(&server)
        .ip_geolocation
        .get_user_risk(None)
        .await
        .expect_err("429");
    assert_eq!(err.kind(), ErrorKind::InvalidRequest);
    assert_eq!(err.status(), Some(429));
    server.verify().await;
}

#[tokio::test(flavor = "current_thread")]
async fn trimmed_key_is_sent_and_success_bodies_are_not_scrubbed() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/data/user-risk"))
        .and(header("x-bdc-key", "ris"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string(r#"{"risk":"low","zzUnknownFutureField":"kept-by-passthrough"}"#),
        )
        .expect(1)
        .mount(&server)
        .await;
    let client = Client::builder("  ris  ")
        .expect("builder")
        .base_url(server.uri())
        .max_retries(0)
        .build()
        .expect("client");
    let risk = client
        .ip_geolocation
        .get_user_risk(None)
        .await
        .expect("risk");
    assert_eq!(risk.risk.as_deref(), Some("low"));
    assert!(risk.raw().get().contains("\"risk\""));
    server.verify().await;
}

#[tokio::test(flavor = "current_thread")]
async fn redirect_does_not_forward_the_key() {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};
    use std::thread;
    use std::time::Duration;

    let listener = TcpListener::bind("127.0.0.2:0").expect("bind other host");
    listener.set_nonblocking(true).expect("nonblocking");
    let port = listener.local_addr().expect("addr").port();
    let seen = Arc::new(Mutex::new(Vec::<String>::new()));
    let captured = Arc::clone(&seen);
    thread::spawn(move || {
        let started = std::time::Instant::now();
        while started.elapsed() < Duration::from_secs(2) {
            match listener.accept() {
                Ok((mut sock, _)) => {
                    let mut buf = [0u8; 4096];
                    let n = sock.read(&mut buf).unwrap_or(0);
                    captured
                        .lock()
                        .expect("lock")
                        .push(String::from_utf8_lossy(&buf[..n]).into_owned());
                    let _ = sock.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n{}");
                }
                Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(20));
                }
                Err(_) => break,
            }
        }
    });

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/data/user-risk"))
        .respond_with(
            ResponseTemplate::new(302)
                .insert_header("location", format!("http://127.0.0.2:{port}/elsewhere")),
        )
        .expect(1)
        .mount(&server)
        .await;
    let err = client_with_default_retries(&server)
        .ip_geolocation
        .get_user_risk(None)
        .await
        .expect_err("redirect");
    assert_eq!(err.kind(), ErrorKind::Server);
    assert_eq!(err.status(), Some(302));
    assert!(err.to_string().contains("unexpected redirect"), "{err}");
    server.verify().await;
    thread::sleep(Duration::from_millis(50));
    let requests = seen.lock().expect("lock").clone();
    for request in &requests {
        assert!(
            !request.to_ascii_lowercase().contains("x-bdc-key"),
            "{request}"
        );
    }
    assert!(
        requests.is_empty(),
        "redirect target was contacted: {requests:?}"
    );
}

#[tokio::test(flavor = "current_thread")]
async fn undecodable_success_bodies_are_server_errors() {
    for (body, label) in [
        ("", "empty"),
        ("null", "null"),
        ("not-json", "text"),
        ("[]", "array"),
    ] {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/data/hazard-report"))
            .respond_with(ResponseTemplate::new(200).set_body_string(body))
            .expect(1)
            .mount(&server)
            .await;
        let err = client_for(&server)
            .ip_geolocation
            .get_hazard_report(None)
            .await
            .expect_err(label);
        assert_eq!(err.kind(), ErrorKind::Server, "{label}");
        assert_eq!(err.status(), Some(200), "{label}");
        server.verify().await;
    }
}

#[tokio::test(flavor = "current_thread")]
async fn network_errors_retry_with_the_default_attempt_count() {
    use std::io::Read;
    use std::net::TcpListener;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;
    use std::thread;

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().expect("addr");
    let hits = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&hits);
    listener.set_nonblocking(true).expect("nonblocking");
    thread::spawn(move || {
        let started = std::time::Instant::now();
        while started.elapsed() < Duration::from_secs(4) {
            match listener.accept() {
                Ok((mut sock, _)) => {
                    count.fetch_add(1, Ordering::SeqCst);
                    let mut buf = [0u8; 1024];
                    let _ = sock.read(&mut buf);
                    drop(sock);
                }
                Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(15));
                }
                Err(_) => break,
            }
        }
    });
    let client = Client::builder("test-key")
        .expect("builder")
        .base_url(format!("http://{addr}"))
        .timeout(Duration::from_secs(2))
        .build()
        .expect("client");
    let err = client
        .ip_geolocation
        .get(None, "en")
        .await
        .expect_err("reset");
    assert_eq!(err.kind(), ErrorKind::Network);
    assert!(!err.is_timeout(), "{err}");
    assert_eq!(hits.load(Ordering::SeqCst), 3);
}

#[tokio::test(flavor = "current_thread")]
async fn timeout_covers_a_stalled_body_and_retries() {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;
    use std::thread;

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().expect("addr");
    let hits = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&hits);
    listener.set_nonblocking(true).expect("nonblocking");
    thread::spawn(move || {
        let started = std::time::Instant::now();
        while started.elapsed() < Duration::from_secs(4) {
            match listener.accept() {
                Ok((mut sock, _)) => {
                    count.fetch_add(1, Ordering::SeqCst);
                    let _ = sock.set_nonblocking(false);
                    let mut buf = [0u8; 2048];
                    let _ = sock.read(&mut buf);
                    let _ = sock.write_all(
                        b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 32\r\n\r\n",
                    );
                    let _ = sock.set_read_timeout(Some(Duration::from_millis(400)));
                    let _ = sock.read(&mut buf);
                }
                Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(15));
                }
                Err(_) => break,
            }
        }
    });
    let client = Client::builder("test-key")
        .expect("builder")
        .base_url(format!("http://{addr}"))
        .timeout(Duration::from_millis(300))
        .build()
        .expect("client");
    let err = client
        .ip_geolocation
        .get(None, "en")
        .await
        .expect_err("stall");
    assert_eq!(err.kind(), ErrorKind::Network);
    assert!(err.is_timeout(), "{err}");
    assert_eq!(hits.load(Ordering::SeqCst), 3);
}
