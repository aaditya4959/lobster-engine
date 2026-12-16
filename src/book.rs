use crate::types::{Order, Price, Side};
use std::collections::{BTreeMap, VecDeque};

#[derive(Debug, Default)]
pub struct OrderBook {
    pub bids: BTreeMap<Price, VecDeque<Order>>, // best bid = highest price in bids (Last Key)
    pub asks: BTreeMap<Price, VecDeque<Order>>, // best ask = lowest price in asks (First Key)
}

impl OrderBook {
    pub fn new() -> Self {
        Self::default()
    }

    // Add an order to the order boook without matching it against existing orders.
    pub fn add_order(&mut self, order: Order) {
        let side = match order.side {
            Side::Buy => &mut self.bids,
            Side::Sell => &mut self.asks,
        };
        side.entry(order.price).or_default().push_back(order);
    }

    pub fn best_bid(&self) -> Option<Price> {
        self.bids.keys().next_back().copied()
    }

    pub fn best_ask(&self) -> Option<Price> {
        self.asks.keys().next().copied()
    }

    pub fn spread(&self) -> Option<Price> {
        self.best_ask()?.checked_sub(self.best_bid()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_book() {
        let book = OrderBook::new();
        assert_eq!(book.best_bid(), None);
        assert_eq!(book.best_ask(), None);
        assert_eq!(book.spread(), None);
    }

    #[test]
    fn best_prices_and_spread() {
        let mut book = OrderBook::new();
        book.add_order(Order::new(1, Side::Buy, 3900, 25));
        book.add_order(Order::new(2, Side::Buy, 4000, 8));
        book.add_order(Order::new(3, Side::Sell, 4200, 10));
        book.add_order(Order::new(4, Side::Sell, 4500, 20));

        assert_eq!(book.best_bid(), Some(4000));
        assert_eq!(book.best_ask(), Some(4200));
        assert_eq!(book.spread(), Some(200));
    }

    #[test]
    fn same_price_keeps_time_order() {
        let mut book = OrderBook::new();
        book.add_order(Order::new(1, Side::Buy, 4000, 5));
        book.add_order(Order::new(2, Side::Buy, 4000, 7));

        let ids: Vec<_> = book.bids[&4000].iter().map(|o| o.id).collect();
        assert_eq!(ids, vec![1, 2]); // first in, first out
    }
}
