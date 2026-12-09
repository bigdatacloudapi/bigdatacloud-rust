//! Network Engineering sample.
//! Run: `BIGDATACLOUD_API_KEY=... cargo run --example network_engineering`

use bigdatacloud::{
    AsnRankQuery, BgpPrefixQuery, Client, NetworkByCidrQuery, TorExitQuery, EXAMPLE_ASN,
    EXAMPLE_CIDR,
};

#[tokio::main(flavor = "current_thread")]
async fn main() -> bigdatacloud::Result<()> {
    let client = Client::from_environment()?;
    let network = &client.network_engineering;

    let asn = network
        .get_asn_info_full(EXAMPLE_ASN, "en", Some(10))
        .await?;
    println!(
        "{} receives from {:?}",
        asn.asn.as_deref().unwrap_or(""),
        asn.total_receiving_from
    );

    let page = network
        .get_receiving_from(EXAMPLE_ASN, Some(10), Some(0), "en")
        .await?;
    println!(
        "upstream page {}",
        page.receiving_from
            .as_ref()
            .map(|rows| rows.len())
            .unwrap_or(0)
    );

    let page = network
        .get_transit_to(EXAMPLE_ASN, None, None, "en")
        .await?;
    println!("transit {}", page.total_transit_to.unwrap_or(0));

    let ranks = network
        .get_asn_rank_list(Some(&AsnRankQuery {
            batch_size: Some(10),
            offset: Some(0),
            ..Default::default()
        }))
        .await?;
    println!(
        "ranked asns {}",
        ranks.asns.as_ref().map(|rows| rows.len()).unwrap_or(0)
    );

    let prefixes = network
        .get_bgp_prefixes(Some(&BgpPrefixQuery {
            asn: Some(EXAMPLE_ASN),
            ipv4: Some(true),
            batch_size: Some(10),
            ..Default::default()
        }))
        .await?;
    println!("prefixes {}", prefixes.total.unwrap_or(0));

    let stats = network.get_address_space_stats_ipv4().await?;
    println!("announced {:?}", stats.total_announced);

    let cidr = network
        .get_networks_by_cidr(
            EXAMPLE_CIDR,
            Some(&NetworkByCidrQuery {
                depth_limit: Some(1),
                ..Default::default()
            }),
        )
        .await?;
    println!("cidr {}", cidr.cidr.as_deref().unwrap_or(""));

    let exits = network
        .get_tor_exit_nodes(Some(&TorExitQuery {
            batch_size: Some(10),
            ..Default::default()
        }))
        .await?;
    println!("tor exits {}", exits.total.unwrap_or(0));
    Ok(())
}
