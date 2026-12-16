use serde::Serialize;

/// Who a rating profile belongs to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlayerIdentity {
    pub id: String,
    pub display_name: String,
}
