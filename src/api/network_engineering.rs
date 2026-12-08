use super::{AsnRankQuery, BgpPrefixQuery, NetworkByCidrQuery, TorExitQuery};
use crate::error::{Error, Result};
use crate::http_client::HttpClient;
use crate::models::{
    AddressSpaceStatsIpv4, AsnInfoFullResponse, AsnRankListResponse, AsnReceivingFromResponse,
    AsnTransitToResponse, NetworkByCidrResponse, PrefixesListResponse, TorExitNodesResponse,
};
use crate::query::Query;
use crate::validate::{limit, required};

/// Network Engineering package.
#[derive(Clone, Debug)]
pub struct NetworkEngineeringApi {
    http: HttpClient,
}

impl NetworkEngineeringApi {
    pub(crate) fn new(http: HttpClient) -> Self {
        Self { http }
    }

    /// Extended ASN record.
    ///
    /// `peers_cap` caps the embedded peer lists and must be at most 50.
    /// `None` omits it. An empty `locality_language` is omitted.
    pub async fn get_asn_info_full(
        &self,
        asn: &str,
        locality_language: &str,
        peers_cap: Option<u32>,
    ) -> Result<AsnInfoFullResponse> {
        required(asn, "asn")?;
        if let Some(cap) = peers_cap {
            limit(cap, 50, "peersCap")?;
        }
        let mut query = Query::new();
        query.push("asn", asn);
        query.text_or_omit("localityLanguage", locality_language);
        if let Some(cap) = peers_cap {
            query.number("peersCap", cap);
        }
        self.http.get_json("/data/asn-info-full", &query).await
    }

    /// One page of upstream providers.
    ///
    /// `batch_size` defaults to 10 and `offset` defaults to 0 when `None`.
    /// `batchSize` must be at most 50. Both are always sent because the
    /// endpoint requires them.
    pub async fn get_receiving_from(
        &self,
        asn: &str,
        batch_size: Option<u32>,
        offset: Option<u32>,
        locality_language: &str,
    ) -> Result<AsnReceivingFromResponse> {
        let query = required_page(asn, batch_size, offset, locality_language)?;
        self.http
            .get_json("/data/asn-info-receiving-from", &query)
            .await
    }

    /// One page of downstream transit customers.
    ///
    /// `batch_size` defaults to 10 and `offset` defaults to 0 when `None`.
    /// `batchSize` must be at most 50. Both are always sent because the
    /// endpoint requires them.
    pub async fn get_transit_to(
        &self,
        asn: &str,
        batch_size: Option<u32>,
        offset: Option<u32>,
        locality_language: &str,
    ) -> Result<AsnTransitToResponse> {
        let query = required_page(asn, batch_size, offset, locality_language)?;
        self.http
            .get_json("/data/asn-info-transit-to", &query)
            .await
    }

    /// One page of the ASN rank list. Pass `None` to omit every optional parameter.
    pub async fn get_asn_rank_list(
        &self,
        query: Option<&AsnRankQuery<'_>>,
    ) -> Result<AsnRankListResponse> {
        let mut built = Query::new();
        if let Some(query) = query {
            page(
                &mut built,
                query.batch_size,
                query.offset,
                1000,
                query.sort,
                query.order,
                query.locality_language,
            )?;
        }
        self.http.get_json("/data/asn-rank-list", &built).await
    }

    /// One page of active BGP prefixes. Pass `None` to omit every optional parameter.
    pub async fn get_bgp_prefixes(
        &self,
        query: Option<&BgpPrefixQuery<'_>>,
    ) -> Result<PrefixesListResponse> {
        let mut built = Query::new();
        if let Some(query) = query {
            built.text("asn", query.asn);
            built.flag("isv4", query.ipv4);
            built.flag("bogonsOnly", query.bogons_only);
            page(
                &mut built,
                query.batch_size,
                query.offset,
                1000,
                query.sort,
                query.order,
                query.locality_language,
            )?;
        }
        self.http.get_json("/data/prefixes-list", &built).await
    }

    /// IPv4 address-space statistics. This endpoint takes no parameters.
    pub async fn get_address_space_stats_ipv4(&self) -> Result<AddressSpaceStatsIpv4> {
        self.http
            .get_json("/data/address-space-stats-ipv4", &Query::new())
            .await
    }

    /// Networks inside a CIDR such as `8.0.0.0/8`.
    ///
    /// Pass `None` for `query` to omit every optional parameter.
    pub async fn get_networks_by_cidr(
        &self,
        cidr: &str,
        query: Option<&NetworkByCidrQuery<'_>>,
    ) -> Result<NetworkByCidrResponse> {
        required(cidr, "cidr")?;
        if matches!(query.and_then(|item| item.depth_limit), Some(0)) {
            return Err(Error::configuration("depthLimit must be at least 1"));
        }
        let mut built = Query::new();
        built.push("cidr", cidr);
        if let Some(query) = query {
            if let Some(depth) = query.depth_limit {
                built.number("depthLimit", depth);
            }
            built.text("localityLanguage", query.locality_language);
            if let Some(batch) = query.subnets_batch_size {
                limit(batch, 20, "subnetsBatchSize")?;
                built.number("subnetsBatchSize", batch);
            }
            if let Some(offset) = query.subnets_offset {
                built.number("subnetsOffset", offset);
            }
        }
        self.http.get_json("/data/network-by-cidr", &built).await
    }

    /// One page of Tor exit nodes. Pass `None` to omit every optional parameter.
    pub async fn get_tor_exit_nodes(
        &self,
        query: Option<&TorExitQuery<'_>>,
    ) -> Result<TorExitNodesResponse> {
        let mut built = Query::new();
        if let Some(query) = query {
            page(
                &mut built,
                query.batch_size,
                query.offset,
                1000,
                query.sort,
                query.order,
                query.locality_language,
            )?;
        }
        self.http
            .get_json("/data/tor-exit-nodes-list", &built)
            .await
    }
}

fn required_page(
    asn: &str,
    batch_size: Option<u32>,
    offset: Option<u32>,
    locality_language: &str,
) -> Result<Query> {
    required(asn, "asn")?;
    let batch = batch_size.unwrap_or(10);
    let offset = offset.unwrap_or(0);
    limit(batch, 50, "batchSize")?;
    let mut query = Query::new();
    query.push("asn", asn);
    query.number("batchSize", batch);
    query.number("offset", offset);
    query.text_or_omit("localityLanguage", locality_language);
    Ok(query)
}

fn page(
    query: &mut Query,
    batch_size: Option<u32>,
    offset: Option<u32>,
    batch_max: u32,
    sort: Option<&str>,
    order: Option<&str>,
    locality_language: Option<&str>,
) -> Result<()> {
    if let Some(batch) = batch_size {
        limit(batch, batch_max, "batchSize")?;
        query.number("batchSize", batch);
    }
    if let Some(offset) = offset {
        query.number("offset", offset);
    }
    query.text("sort", sort);
    query.text("order", order);
    query.text("localityLanguage", locality_language);
    Ok(())
}
