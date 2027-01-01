use sim_data::garrison_shipments::Order;

#[derive(Clone, Debug, Default)]
pub struct GarrisonShipments {
    /// The orders of the simulated server, in the order in which they were placed.
    pub placed: Vec<PlacedOrder>,
    /// What the client knows of them since the last landing-page request.
    pub landing: Vec<LandingRow>,
    pub npc: Option<ShipmentNpc>,
}

#[derive(Clone, Copy, Debug)]
pub struct PlacedOrder {
    pub order_id: u32,
    pub container_id: u32,
    pub start: i64,
    pub seconds: u32,
}

impl PlacedOrder {
    pub fn end(&self) -> i64 {
        self.start + i64::from(self.seconds)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct LandingRow {
    /// The order that runs, or the last one when all are ready.
    pub current: PlacedOrder,
    pub ready: usize,
    pub total: usize,
    pub capacity: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct ShipmentNpc {
    pub order_id: u32,
    pub plot_id: u32,
}

impl GarrisonShipments {
    pub fn of_container(&self, container_id: u32) -> impl Iterator<Item = &PlacedOrder> {
        self.placed
            .iter()
            .filter(move |order| order.container_id == container_id)
    }

    /// INFERRED: the orders of one container run one after the other.
    pub fn place(&mut self, order_id: u32, order: &Order, now: i64) {
        let last_end = self.of_container(order.container_id).last();
        let start = last_end.map_or(now, |last| last.end().max(now));
        self.placed.push(PlacedOrder {
            order_id,
            container_id: order.container_id,
            start,
            seconds: order.seconds,
        });
    }

    pub fn landing_row(&self, container_id: u32, capacity: u32, now: i64) -> Option<LandingRow> {
        let last = *self.of_container(container_id).last()?;
        let running = self
            .of_container(container_id)
            .find(|order| order.end() > now);
        Some(LandingRow {
            current: running.copied().unwrap_or(last),
            ready: self
                .of_container(container_id)
                .filter(|order| order.end() <= now)
                .count(),
            total: self.of_container(container_id).count(),
            capacity,
        })
    }

    pub fn landing_containers(&self) -> Vec<u32> {
        let mut containers = Vec::new();
        for order in &self.placed {
            if !containers.contains(&order.container_id) {
                containers.push(order.container_id);
            }
        }
        containers
    }
}
