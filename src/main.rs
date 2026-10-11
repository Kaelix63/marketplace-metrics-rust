mod marketplace_metrics;
use marketplace_metrics::{report, MetricReport};

#[derive(Debug)]
struct SellerAsset { seller_id: String, sku: String, available: u32 }

#[derive(Debug, Clone)]
struct BuyerUpdate { buyer_id: String, order_id: String, accepted: bool }

fn handoff_metric(asset: &SellerAsset, update: &BuyerUpdate) -> Option<MetricReport> {
    if update.accepted && asset.available > 0 {
        Some(MetricReport {
            metric: "marketplace.order_handoff".into(),
            value: 1.0,
            metric_type: "counter".into(),
            tags: format!(r#"{{"seller_id":"{}","sku":"{}","buyer_id":"{}","order_id":"{}"}}"#, asset.seller_id, asset.sku, update.buyer_id, update.order_id),
            idempotency_key: format!("handoff:{}", update.order_id),
        })
    } else { None }
}

fn main() -> Result<(), marketplace_metrics::MetricsError> {
    let asset = SellerAsset { seller_id: "seller-42".into(), sku: "sku-7".into(), available: 3 };
    let update = BuyerUpdate { buyer_id: "buyer-9".into(), order_id: "order-1001".into(), accepted: true };
    let metric = handoff_metric(&asset, &update).expect("accepted order with stock");
    let data = report(&metric)?;
    println!("reported {}: {}", metric.metric, data);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_accepted_in_stock_orders_emit_handoff() {
        let asset = SellerAsset { seller_id: "s".into(), sku: "x".into(), available: 1 };
        let accepted = BuyerUpdate { buyer_id: "b".into(), order_id: "o".into(), accepted: true };
        let declined = BuyerUpdate { accepted: false, ..accepted.clone() };
        assert_eq!(handoff_metric(&asset, &accepted).unwrap().value, 1.0);
        assert!(handoff_metric(&asset, &declined).is_none());
    }
}
