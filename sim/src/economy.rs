use serde::{Serialize, Deserialize};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ResourceType {
    Food,
    Water,
    Wood,
    Stone,
    Tools,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Order {
    pub agent_id: u64,
    pub resource: ResourceType,
    pub quantity: f32,
    pub price: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Market {
    pub sell_orders: HashMap<ResourceType, Vec<Order>>,
    pub buy_orders: HashMap<ResourceType, Vec<Order>>,
    pub historical_prices: HashMap<ResourceType, f32>,
}

impl Default for Market {
    fn default() -> Self {
        let mut historical_prices = HashMap::new();
        historical_prices.insert(ResourceType::Food, 1.0);
        historical_prices.insert(ResourceType::Water, 0.5);
        historical_prices.insert(ResourceType::Wood, 2.0);
        historical_prices.insert(ResourceType::Stone, 3.0);
        historical_prices.insert(ResourceType::Tools, 10.0);

        Market {
            sell_orders: HashMap::new(),
            buy_orders: HashMap::new(),
            historical_prices,
        }
    }
}

impl Market {
    pub fn resolve_trades(&mut self, ecs: &mut hecs::World) {
        // Double auction resolution logic goes here
        // For each resource type, sort buy orders descending, sell orders ascending.
        // Match them while buy_price >= sell_price
        
        let mut trades = Vec::new();
        
        for res_type in [ResourceType::Food, ResourceType::Water, ResourceType::Wood, ResourceType::Stone, ResourceType::Tools].iter() {
            let buys = self.buy_orders.entry(res_type.clone()).or_insert_with(Vec::new);
            let sells = self.sell_orders.entry(res_type.clone()).or_insert_with(Vec::new);
            
            buys.sort_by(|a, b| b.price.partial_cmp(&a.price).unwrap());
            sells.sort_by(|a, b| a.price.partial_cmp(&b.price).unwrap());
            
            let mut b_idx = 0;
            let mut s_idx = 0;
            let mut last_price = *self.historical_prices.get(res_type).unwrap_or(&1.0);
            
            while b_idx < buys.len() && s_idx < sells.len() {
                let buy = &mut buys[b_idx];
                let sell = &mut sells[s_idx];
                
                if buy.price >= sell.price {
                    let trade_price = (buy.price + sell.price) / 2.0;
                    let quantity = buy.quantity.min(sell.quantity);
                    
                    if quantity > 0.0 {
                        trades.push((buy.agent_id, sell.agent_id, res_type.clone(), quantity, trade_price));
                        
                        buy.quantity -= quantity;
                        sell.quantity -= quantity;
                        last_price = trade_price;
                    }
                    
                    if buy.quantity <= 0.01 { b_idx += 1; }
                    if sell.quantity <= 0.01 { s_idx += 1; }
                } else {
                    break;
                }
            }
            
            self.historical_prices.insert(res_type.clone(), last_price);
            
            // Clean up empty orders
            buys.retain(|o| o.quantity > 0.01);
            sells.retain(|o| o.quantity > 0.01);
        }
        
        // Execute trades against ECS agents
        for (buyer_id, seller_id, res_type, qty, price) in trades {
            let mut b_ent = None;
            let mut s_ent = None;
            for (e, id) in ecs.query::<&crate::agents::Identity>().iter() {
                if id.id == buyer_id { b_ent = Some(e); }
                if id.id == seller_id { s_ent = Some(e); }
            }
            
            if let (Some(b), Some(s)) = (b_ent, s_ent) {
                // To avoid borrow conflicts, extract and modify sequentially
                let mut b_inv = {
                    if let Ok(inv) = ecs.get::<&crate::agents::Inventory>(b) {
                        (*inv).clone()
                    } else { continue; }
                };
                let mut s_inv = {
                    if let Ok(inv) = ecs.get::<&crate::agents::Inventory>(s) {
                        (*inv).clone()
                    } else { continue; }
                };
                
                let cost = qty * price;
                if b_inv.coin >= cost {
                    b_inv.coin -= cost;
                    s_inv.coin += cost;
                    
                    match res_type {
                        ResourceType::Food => { b_inv.food += qty; s_inv.food -= qty; },
                        ResourceType::Water => { b_inv.water += qty; s_inv.water -= qty; },
                        ResourceType::Wood => { b_inv.wood += qty; s_inv.wood -= qty; },
                        ResourceType::Stone => { b_inv.stone += qty; s_inv.stone -= qty; },
                        ResourceType::Tools => { b_inv.tools += qty as u32; s_inv.tools -= qty as u32; },
                    }
                    
                    let _ = ecs.insert(b, (b_inv,));
                    let _ = ecs.insert(s, (s_inv,));
                }
            }
        }
    }
}
