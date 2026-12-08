/// Optional parameters for [`crate::api::NetworkEngineeringApi::get_asn_rank_list`].
///
/// Unset fields are omitted. The server defaults are `batchSize=10`, `offset=0`,
/// `sort=rank` and `order=asc`. `sort` accepts `rank`, `asn`, `asnNumeric`,
/// `organisation` or `countryCode`. `order` accepts `asc` or `desc`.
/// `batchSize` must be at most 1000.
#[derive(Debug, Clone, Default)]
pub struct AsnRankQuery<'a> {
    pub batch_size: Option<u32>,
    pub offset: Option<u32>,
    pub sort: Option<&'a str>,
    pub order: Option<&'a str>,
    pub locality_language: Option<&'a str>,
}

/// Optional parameters for [`crate::api::NetworkEngineeringApi::get_bgp_prefixes`].
///
/// Unset fields are omitted. The server defaults are `batchSize=10`, `offset=0`,
/// `sort=bgpPrefixNetworkAddress`, `order=asc`, `bogonsOnly=false` and `isv4=true`.
/// `sort` accepts `bgpPrefix`, `bgpPrefixNetworkAddress`, `bgpPrefixLastAddress`,
/// `registryStatus`, `isBogon`, `isAnnounced` or `carriers`. `batchSize` must be
/// at most 1000.
#[derive(Debug, Clone, Default)]
pub struct BgpPrefixQuery<'a> {
    pub asn: Option<&'a str>,
    /// Maps to the `isv4` query parameter.
    pub ipv4: Option<bool>,
    pub bogons_only: Option<bool>,
    pub batch_size: Option<u32>,
    pub offset: Option<u32>,
    pub sort: Option<&'a str>,
    pub order: Option<&'a str>,
    pub locality_language: Option<&'a str>,
}

/// Optional parameters for [`crate::api::NetworkEngineeringApi::get_tor_exit_nodes`].
///
/// Unset fields are omitted. The server defaults are `batchSize=10`, `offset=0`,
/// `sort=ip` and `order=asc`. `sort` accepts `ip`, `countryCode`, `countryName`
/// or `carriers`. `batchSize` must be at most 1000.
#[derive(Debug, Clone, Default)]
pub struct TorExitQuery<'a> {
    pub batch_size: Option<u32>,
    pub offset: Option<u32>,
    pub sort: Option<&'a str>,
    pub order: Option<&'a str>,
    pub locality_language: Option<&'a str>,
}

/// Optional parameters for [`crate::api::NetworkEngineeringApi::get_networks_by_cidr`].
///
/// Unset fields are omitted. The server defaults are `depthLimit=1`,
/// `localityLanguage=en`, `subnetsBatchSize=20` and `subnetsOffset=0`.
/// `subnetsBatchSize` must be at most 20.
#[derive(Debug, Clone, Default)]
pub struct NetworkByCidrQuery<'a> {
    pub depth_limit: Option<u32>,
    pub locality_language: Option<&'a str>,
    pub subnets_batch_size: Option<u32>,
    pub subnets_offset: Option<u32>,
}
