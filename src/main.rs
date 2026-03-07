use anyhow::Result;
use tor_chanmgr::{ChanMgr, ChanMgrConfig, ChannelConfig, ChannelConfigBuilder, Dormancy};
use tor_memquota::Config as MemquotaConfig;
use tor_memquota::mtracker::MemoryQuotaTracker;
use tor_netdir::params::NetParameters;
use tor_rtcompat::PreferredRuntime;

#[tokio::main]
async fn main() -> Result<()> {
    // RUST_LOG=debug
    tracing_subscriber::fmt::init();

    let runtime = PreferredRuntime::current().unwrap();

    // let outbound_proxy = None;
    let outbound_proxy = "socks5://myuser:mypass@192.168.1.1:9050";
    // let outbound_proxy = "https://myuser:mypass@192.168.1.1:9050";
    let outbound_proxy = Some(outbound_proxy.parse().unwrap());
    let cfg: ChannelConfig = ChannelConfigBuilder::new()
        .outbound_proxy(outbound_proxy)
        .build()
        .unwrap();
    let config = ChanMgrConfig::new(cfg);

    let dormancy = Dormancy::default();
    let netparams = NetParameters::default();

    let memquota_config = MemquotaConfig::builder().build().unwrap();
    let memquota = MemoryQuotaTracker::new(&runtime, memquota_config).unwrap();

    let chan_mgr = ChanMgr::new(runtime.clone(), config, dormancy, &netparams, memquota).unwrap();

    // let target = OwnedChanTarget::from_chan_target(target);
    // let usage = ChannelUsage::Dir;

    // let (channel, _) = chan_manager.get_or_launch(&target, usage).await?;

    // let cb = ChannelBuilder::new();

    Ok(())
}
