use crate::auth::Claims;
use uuid::Uuid;

pub fn require_admin(claims: &Claims) -> bool {
    claims.role == "admin"
}
pub fn can_modify(claims: &Claims, owner_id: Uuid) -> bool {
    claims.sub == owner_id || claims.role == "admin"
}
