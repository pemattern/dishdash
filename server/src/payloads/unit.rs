use lib::Payload;

use crate::{
    models::UnitModel,
    types::{PhysicalQuantityCode, UnitCode, UnitSystemCode},
};

#[allow(dead_code)]
#[derive(Payload)]
#[payload(read_only, from_model = UnitModel)]
struct UnitPayload {
    pub code: UnitCode,
    pub physical_quantity_code: PhysicalQuantityCode,
    pub unit_system_code: UnitSystemCode,
    pub symbol: String,
    pub si_factor: f64,
}
