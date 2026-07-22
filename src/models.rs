use serde::Serialize;

#[derive(Serialize, Clone)]
pub struct Asset {
    pub id: i64,
    pub name: String,
    pub unit_value: f64,
}

pub struct UserRecord {
    pub id: i64,
    pub username: String,
    pub password_hash: String,
}

/// Uma posição do usuário em um ativo: quanto ele possui de um determinado
/// ativo, junto com os dados do ativo em si (nome e valor unitário).
#[derive(Serialize, Clone)]
pub struct Holding {
    pub asset_id: i64,
    pub name: String,
    pub unit_value: f64,
    pub quantity: f64,
}

impl Holding {
    /// Valor total investido nesse ativo (quantidade * valor unitário).
    pub fn total_value(&self) -> f64 {
        self.unit_value * self.quantity
    }
}
