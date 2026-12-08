use super::{AsnPeer, Carrier, GeoPoint};
use serde::{Deserialize, Serialize};
use serde_json::Value;

response! {
    /// Short ASN record.
    pub struct AsnInfoResponse {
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

response! {
    /// Extended ASN record, including a capped peer sample and the service area.
    pub struct AsnInfoFullResponse {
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
        total_receiving_from: i64,
        rank: i64,
        receiving_from: Vec<AsnPeer>,
        rank_text: String,
        total_transit_to: i64,
        transit_to: Vec<AsnPeer>,
        confidence_area: Vec<GeoPoint>,
    }
}

response! {
    /// One page of upstream providers for an ASN.
    pub struct AsnReceivingFromResponse {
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
        total_receiving_from: i64,
        rank: i64,
        receiving_from: Vec<AsnPeer>,
        rank_text: String,
    }
}

response! {
    /// One page of downstream networks an ASN provides transit to.
    pub struct AsnTransitToResponse {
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
        total_transit_to: i64,
        transit_to: Vec<AsnPeer>,
    }
}

response! {
    /// One page of the ASN rank list.
    pub struct AsnRankListResponse {
        total: i64,
        offset: i64,
        batch: i64,
        asns: Vec<AsnPeer>,
    }
}

model! {
    /// One announced BGP prefix.
    pub struct BgpPrefix {
        bgp_prefix: String,
        bgp_prefix_network_address: String,
        bgp_prefix_last_address: String,
        registry_status: String,
        is_bogon: bool,
        is_announced: bool,
        carriers: Vec<AsnPeer>,
    }
}

response! {
    /// One page of active BGP prefixes.
    pub struct PrefixesListResponse {
        total: i64,
        offset: i64,
        batch: i64,
        prefixes: Vec<BgpPrefix>,
    }
}

model! {
    /// Address counts for one regional registry inside a distribution bucket.
    pub struct RegistrySlice {
        name: String,
        /// Address count. Values can exceed 64 bits, so this is a `u128`.
        total_addresses: u128,
        total_announced: i64,
        total_bogon: i64,
    }
}

model! {
    /// One bucket of the IPv4 address-space distribution.
    pub struct AddressDistribution {
        name: String,
        /// Address count. Values can exceed 64 bits, so this is a `u128`.
        total_addresses: u128,
        total_announced: i64,
        total_bogon: i64,
        rirs: Vec<RegistrySlice>,
    }
}

response! {
    /// IPv4 address-space monitoring snapshot.
    pub struct AddressSpaceStatsIpv4 {
        /// Address count. Values can exceed 64 bits, so this is a `u128`.
        total_addresses: u128,
        total_announced: i64,
        total_bogon: i64,
        distribution: Vec<AddressDistribution>,
        updated: String,
        bgp_data_time_stamp: String,
        registry_data_time_stamp: String,
    }
}

model! {
    /// A subnet range inside a CIDR network.
    pub struct Subnet {
        start_address: String,
        end_address: String,
        organisation: String,
        registered_country: String,
        registered_country_name: String,
    }
}

model! {
    /// One network row inside a CIDR lookup.
    ///
    /// `subnets` is an untyped array in the public schema, so each element is kept as JSON.
    pub struct CidrNetwork {
        cidr: String,
        #[serde(rename = "type")]
        network_type: String,
        deep_count: i64,
        /// Announced address count. IPv6 values can exceed 64 bits, so this is a `u128`.
        total_announced: u128,
        /// Size of the range in addresses. IPv6 values can exceed 64 bits, so this is a `u128`.
        size: u128,
        bogons_count: i64,
        subnets: Vec<Value>,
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
        total_subnets: i64,
    }
}

model! {
    /// The focused network object on a CIDR lookup, including typed subnets.
    pub struct CidrNetworkDetail {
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
        total_subnets: i64,
        subnets: Vec<Subnet>,
    }
}

response! {
    /// Networks announced inside a CIDR.
    pub struct NetworkByCidrResponse {
        cidr: String,
        parent: String,
        networks: Vec<CidrNetwork>,
        network: CidrNetworkDetail,
    }
}

model! {
    /// One Tor exit node.
    pub struct TorExitNode {
        ip: String,
        country_name: String,
        country_code: String,
        carriers: Vec<Carrier>,
    }
}

response! {
    /// One page of geolocated Tor exit nodes.
    pub struct TorExitNodesResponse {
        total: i64,
        offset: i64,
        batch: i64,
        nodes: Vec<TorExitNode>,
    }
}

response! {
    /// Network registration for an IP address.
    pub struct NetworkByIpResponse {
        ip: String,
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
