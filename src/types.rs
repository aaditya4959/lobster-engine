pub type OrderId = u64;
pub type Price = u64;
pub type Quantity = u64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Buy,
    Sell,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    pub id: OrderId,
    pub side: Side,
    pub price: Price,
    pub quantity: Quantity,
}

impl Order {
    pub fn new(id: OrderId, side: Side, price: Price, quantity: Quantity) -> Self {
        Self {
            id,
            side,
            price,
            quantity,
        }
    }

    pub fn is_buy(&self) -> bool {
        self.side == Side::Buy
    }

    pub fn is_sell(&self) -> bool {
        self.side == Side::Sell
    }
}

/// maker : the existing order lying in the order book , taker : incoming order that hits the maker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trade {
    pub maker_id: OrderId,
    pub taker_id: OrderId,
    pub price: Price,
    pub quantity: Quantity,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_order() {
        let o = Order::new(1, Side::Buy, 4000, 10);
        assert_eq!(o.side, Side::Buy);
        assert_eq!(o.price, 4000);
        assert_eq!(o.quantity, 10);
    }

    #[test]
    fn is_buy_works() {
        assert!(Order::new(1, Side::Buy, 4000, 10).is_buy());
        assert!(!Order::new(2, Side::Sell, 4000, 10).is_buy());
    }
}
