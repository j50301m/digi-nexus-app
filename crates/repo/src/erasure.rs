//! Account erasure and replay writes share one transaction lock.

use entity::{replays, users};
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, ConnectionTrait, DatabaseBackend, EntityTrait,
    QueryFilter, QuerySelect, Statement,
};
use uuid::Uuid;

use crate::RepoError;

pub async fn lock(conn: &impl ConnectionTrait) -> Result<(), RepoError> {
    conn.execute_raw(Statement::from_string(
        DatabaseBackend::Postgres,
        "SELECT pg_advisory_xact_lock(hashtextextended('diginexus:replay-privacy', 0))",
    ))
    .await?;
    Ok(())
}

pub fn clear_origin_owner(data: &mut serde_json::Value) {
    if let Some(origin) = data
        .get_mut("origin")
        .and_then(serde_json::Value::as_object_mut)
    {
        origin.remove("owner");
    }
}

pub fn clear_deck_metadata(data: &mut serde_json::Value, seat: usize) -> Result<(), RepoError> {
    let key = if seat == 0 { "deck_a" } else { "deck_b" };
    if let Some(code) = data["origin"][key].as_str().filter(|code| !code.is_empty()) {
        let mut deck = deck_codec::decode(code)
            .map_err(|_| RepoError::InvalidReplay("invalid origin deck"))?;
        deck.name.clear();
        deck.icon = None;
        data["origin"][key] = deck_codec::encode(&deck)
            .map_err(|_| RepoError::InvalidReplay("invalid origin deck"))?
            .into();
    }
    Ok(())
}

pub fn is_local(data: &serde_json::Value, owners: [Option<Uuid>; 2]) -> bool {
    if owners[0].is_some() && owners[1].is_some() && owners[0] != owners[1] {
        return false;
    }
    data["origin"]["owner"].as_str().is_some()
        || !data["origin"]["bot"].is_null()
        || (owners[0].is_some() && owners[0] == owners[1])
}

pub async fn erase_user(conn: &impl ConnectionTrait, id: Uuid) -> Result<(), RepoError> {
    crate::recording::erase_user(conn, id).await?;
    loop {
        let rows = replays::Entity::find()
            .filter(
                sea_orm::Condition::any()
                    .add(replays::Column::Player0UserId.eq(id))
                    .add(replays::Column::Player1UserId.eq(id))
                    .add(sea_orm::sea_query::Expr::cust_with_values(
                        "data->'origin'->>'owner' = $1",
                        [id.to_string()],
                    )),
            )
            .limit(64)
            .all(conn)
            .await?;
        if rows.is_empty() {
            break;
        }
        for row in rows {
            let owners = [row.player0_user_id, row.player1_user_id];
            if is_local(&row.data, owners) {
                replays::Entity::delete_by_id(row.id).exec(conn).await?;
                continue;
            }
            let mut data = row.data.clone();
            clear_origin_owner(&mut data);
            let mut active: replays::ActiveModel = row.into();
            if owners[0] == Some(id) {
                active.player0_user_id = Set(None);
                active.player0_name = Set(String::new());
                active.player0_deleted = Set(true);
                clear_deck_metadata(&mut data, 0)?;
            }
            if owners[1] == Some(id) {
                active.player1_user_id = Set(None);
                active.player1_name = Set(String::new());
                active.player1_deleted = Set(true);
                clear_deck_metadata(&mut data, 1)?;
            }
            active.data = Set(data);
            active.update(conn).await?;
        }
    }
    users::Entity::delete_by_id(id).exec(conn).await?;
    Ok(())
}
