//! Prepare a known expensive response in an explicitly owned disposable Redis.
use std::io::{Read, Write};

use live_match::{
    BotSeat, EngineInput, FrameProjection, MatchOrigin, MatchStore, Recording, RedisStore,
    SeatIdentity, StepOp, advance_record, record_opening, run_step, run_step_with,
};
use serde_json::{Value, json};

type Error = anyhow::Error;

pub(crate) async fn run(cfg: &config::AppConfig) -> Result<(), Error> {
    let project = std::env::var("DIGINEXUS_LOAD_PROJECT")?;
    let url = cfg
        .redis_url()
        .ok_or_else(|| anyhow::anyhow!("REDIS_URL required"))?
        .to_owned();
    if !project.starts_with("diginexus-load-")
        || project.len() != 25
        || !project[15..].bytes().all(|b| b.is_ascii_hexdigit())
        || reqwest::Url::parse(&url)?.host_str() != Some("127.0.0.1")
    {
        anyhow::bail!("fixture requires an owned local load project");
    }
    let mut conn = redis::Client::open(url.clone())?
        .get_multiplexed_async_connection()
        .await?;
    let marker: Option<String> = redis::cmd("GET")
        .arg("diginexus:load-fixture-owner")
        .query_async(&mut conn)
        .await?;
    if marker.as_deref() != Some(&project) {
        anyhow::bail!("isolated Redis ownership marker mismatch");
    }
    anyhow::ensure!(
        cfg.database_url.starts_with("postgres://")
            && reqwest::Url::parse(&cfg.database_url)?.host_str() == Some("127.0.0.1"),
        "fixture requires owned local PostgreSQL"
    );
    let db = sea_orm::Database::connect(&cfg.database_url).await?;
    use sea_orm::{ConnectionTrait, DatabaseBackend, Statement};
    let marker = db
        .query_one_raw(Statement::from_string(
            DatabaseBackend::Postgres,
            "SELECT project FROM replay_test_fixture_owner WHERE id=1",
        ))
        .await?
        .ok_or_else(|| anyhow::anyhow!("missing PostgreSQL fixture owner"))?;
    anyhow::ensure!(
        marker.try_get::<String>("", "project")? == project,
        "PostgreSQL fixture ownership mismatch"
    );
    let uow = repo::UnitOfWork::new(db);
    let store = RedisStore::connect(&url)
        .await?
        .with_recordings(std::sync::Arc::new(crate::recording::PgArchive {
            uow: uow.clone(),
        }));
    anyhow::ensure!(
        store.recording_mode().await? == live_match::RecordingMode::Recorded,
        "fixture requires recorded mode"
    );
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input)?;
    let input: Value = serde_json::from_str(&input)?;
    let owner = input["owner"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("missing owner"))?;
    let uid = uuid::Uuid::parse_str(owner)?;
    let member = uow
        .user_repo()
        .find_by_id(uid)
        .await?
        .ok_or_else(|| anyhow::anyhow!("fixture member missing"))?;
    let registry = engine_core::card_registry();
    let raw: Value = serde_json::from_str(include_str!(
        "../../match-ai/fixtures/reported-expert-game.json"
    ))?;
    let deck = |key: &str| -> Result<engine_core::Deck, Error> {
        Ok(engine_core::Deck {
            main: serde_json::from_value(raw[key]["main"].clone())?,
            eggs: serde_json::from_value(raw[key]["eggs"].clone())?,
        })
    };
    let first = raw["first"]
        .as_u64()
        .ok_or_else(|| anyhow::anyhow!("missing first player"))? as usize;
    let seed = raw["seed"]
        .as_u64()
        .ok_or_else(|| anyhow::anyhow!("missing seed"))?;
    let (mut cont, mut projection) = run_step_with(
        &registry,
        EngineInput::Begin {
            d0: deck("deck_a")?,
            d1: deck("deck_b")?,
            first,
            seed,
        },
        FrameProjection::Recorded,
    )?;
    let origin = MatchOrigin {
        deck_a: input["deck_a"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("missing deck_a"))?
            .into(),
        deck_b: input["deck_b"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("missing deck_b"))?
            .into(),
        first,
        seed,
        bot: Some(BotSeat {
            seat: 1,
            difficulty: 3,
        }),
        manual_breeding_skip: raw["manual_breeding_skip"]
            .as_bool()
            .ok_or_else(|| anyhow::anyhow!("missing breeding policy"))?,
        playground: false,
        owner: Some(owner.into()),
    };
    cont.committed.manual_breeding_skip = origin.manual_breeding_skip;
    let seats = crate::handlers::replays::hotseat_seats(Some((uid, member.display_name)), Some(1))
        .map(|(id, display_name)| SeatIdentity {
            token: id.map(|id| id.to_string()).unwrap_or_default(),
            display_name,
        });
    let mut record = record_opening(
        &registry,
        cont,
        &mut projection,
        origin,
        Some(Recording::new(seats)),
    )?;
    let mut chosen = None;
    for (index, input) in raw["inputs"]
        .as_array()
        .ok_or_else(|| anyhow::anyhow!("missing input tape"))?
        .iter()
        .take(90)
        .enumerate()
    {
        let (_, before) = run_step(
            &registry,
            EngineInput::step(record.cont.clone(), StepOp::Read),
        )?;
        let actor = before
            .output
            .decision
            .as_ref()
            .map_or(before.output.to_act, |d| d.chooser);
        let op = if let Some(action) = input.get("Act") {
            StepOp::Act(serde_json::from_value(action.clone())?)
        } else {
            StepOp::Resume(serde_json::from_value(input["Resume"].clone())?)
        };
        let (next, after) = advance_record(&registry, record.clone(), op)?;
        let battle: usize = after.views[0]
            .view
            .players
            .iter()
            .map(|p| p.battle.len())
            .sum();
        if actor == 0 && after.output.to_act == 1 && after.output.result.is_none() && battle >= 5 {
            chosen = Some((record.clone(), input.clone(), index));
        }
        record = next;
    }
    let (record, input, index) =
        chosen.ok_or_else(|| anyhow::anyhow!("corpus has no complex human-to-BOT response"))?;
    let (id, revision) = store.new_match(record).await?;
    serde_json::to_writer(
        std::io::stdout(),
        &json!({"match_id": id, "revision": revision, "input": input, "input_index": index, "next_chooser": 1}),
    )?;
    std::io::stdout().write_all(b"\n")?;
    Ok(())
}
