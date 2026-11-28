//! `ClientEvent` coverage for previously-silent ops. Drives throwaway `CardDef`s
//! through the public `Engine` to prove each newly-covered board mutation emits its rich
//! event (KeywordChanged / Restricted / LeftField / Revealed / StackTrashed), and that a
//! field-leave on an IMMUNE target (which no-ops) emits NOTHING — the regression that the
//! emission moved from an unconditional `pre_event` into the handler, so it only fires on an
//! actual move.

use crate::*;

const fn dgm(number: &'static str, level: u8) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(level),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(level as i32),
        ..CardDef::EMPTY
    }
}

/// A Lv4 `[Main]` shell — only its `run` (the op batch under test) differs between cards.
const fn effector(number: &'static str, effects: &'static [Effect]) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        effects,
        ..CardDef::EMPTY
    }
}

const fn main_effect(run: fn(&ActivationCtx) -> RunResult) -> Effect {
    Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run,
        },
    )
}

static DUMMY: CardDef = dgm("DUM", 3);
static BIG: CardDef = dgm("BIG", 4);

static GRANT_KW: CardDef = effector(
    "GKW",
    &[main_effect(|ctx| {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::GrantKeyword {
                targets: vec![ctx.game.test_reference(2)],
                keyword: Kw::Blocker,
                duration: crate::DurationData::ThisTurn,
            },
        ]))
    })],
);

static RESTRICT: CardDef = effector(
    "RST",
    &[main_effect(|ctx| {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::Restrict {
                iid: ctx.game.test_reference(2),
                restriction: Restriction::Attack,
                duration: crate::DurationData::ThisTurn,
            },
        ]))
    })],
);

static BOUNCE: CardDef = effector(
    "BNC",
    &[main_effect(|ctx| {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::ReturnToHand {
                iid: ctx.game.test_reference(2),
            },
        ]))
    })],
);

static REVEAL: CardDef = effector(
    "RVL",
    &[main_effect(|_ctx| {
        Ok(crate::OutcomeData::reveal(
            0,
            2,
            RevealRemainder::DeckBottom,
            move |_ctx, batch| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::RouteRevealed {
                        batch,
                        routes: vec![],
                        rest: RevealRemainder::DeckBottom,
                    },
                ]))
            },
        ))
    })],
);

static DEDIGI: CardDef = effector(
    "DDG",
    &[main_effect(|ctx| {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::DeDigivolve {
                iid: ctx.game.test_reference(2),
                max: 1,
            },
        ]))
    })],
);

static FIELD_TO_SEC: CardDef = effector(
    "FTS",
    &[main_effect(|ctx| {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::FieldToSecurity {
                iid: ctx.game.test_reference(2),
                top: true,
                face_up: false,
            },
        ]))
    })],
);

static TRASH_BOTTOM: CardDef = effector(
    "TBD",
    &[main_effect(|ctx| {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::TrashBottomDigivolution {
                iid: ctx.game.test_reference(2),
                count: Declared::Fixed(1),
            },
        ]))
    })],
);

static RET_HAND_TOP: CardDef = effector(
    "RHT",
    &[main_effect(|_ctx| {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::ReturnHandToDeckTop {
                player: 0,
                index: 0,
            },
        ]))
    })],
);

fn on_field(iid: Iid, card: &str) -> Instance {
    Instance::new(iid, vec![card.to_string()])
}

fn main_game() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 3;
    g
}

/// Activate iid-1's `[Main]` and return the committed step's events.
fn run_main(reg: &Registry, g: Game) -> Vec<ClientEvent> {
    let mut e = Engine::new(g, reg);
    let r = crate::cards::common::act_with_reveal_order(&mut e, Action::ActivateMain { iid: 1 });
    assert_eq!(r, StepResult::Idle, "the fixed-op effect commits at once");
    e.events().to_vec()
}

#[test]
fn grant_keyword_emits_keyword_changed() {
    let reg = Registry::new(vec![&GRANT_KW, &DUMMY]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "GKW"));
    g.players[0].battle.push(on_field(2, "DUM"));
    let evs = run_main(&reg, g);
    assert!(
        evs.iter().any(|x| matches!(
            x,
            ClientEvent::KeywordChanged { card: CardRef { iid: Some(2), card: Some(c) }, keyword: Kw::Blocker } if c == "DUM"
        )),
        "expected KeywordChanged(DUM iid 2, Blocker); got {evs:?}"
    );
}

#[test]
fn restrict_emits_restricted() {
    let reg = Registry::new(vec![&RESTRICT, &DUMMY]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "RST"));
    g.players[0].battle.push(on_field(2, "DUM"));
    let evs = run_main(&reg, g);
    assert!(
        evs.iter().any(|x| matches!(
            x,
            ClientEvent::Restricted {
                card: CardRef { iid: Some(2), .. },
                restriction: Restriction::Attack
            }
        )),
        "expected Restricted(iid 2, Attack); got {evs:?}"
    );
}

#[test]
fn bounce_emits_left_field_to_hand() {
    let reg = Registry::new(vec![&BOUNCE, &DUMMY]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "BNC"));
    g.players[0].battle.push(on_field(2, "DUM"));
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let evs = e.events();
    assert!(
        evs.iter().any(|x| matches!(
            x,
            ClientEvent::LeftField { card: CardRef { iid: Some(2), card: Some(c) }, to: Zone::Hand, .. } if c == "DUM"
        )),
        "expected LeftField(DUM iid 2 → Hand); got {evs:?}"
    );
    // The bounce actually happened (display metadata never alters resolution).
    assert!(e.committed().players[0].battle.iter().all(|i| i.iid != 2));
    assert!(e.committed().players[0].hand.iter().any(|c| c == "DUM"));
}

#[test]
fn bounce_immune_target_emits_no_left_field() {
    // REGRESSION: the field-leave event must fire only when the instance ACTUALLY leaves.
    // An `Immunity::ReturnByEffects` target no-ops the bounce, so NO LeftField is logged.
    // Reverting to an unconditional pre-apply emit would log a phantom LeftField here.
    let reg = Registry::new(vec![&BOUNCE, &DUMMY]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "BNC"));
    let mut immune = on_field(2, "DUM");
    immune.buffs_mut().push(Buff::rule(
        BuffKind::Immune(Immunity::ReturnByEffects),
        crate::DurationData::Permanent,
    ));
    g.players[0].battle.push(immune);
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let evs = e.events();
    assert!(
        !evs.iter()
            .any(|x| matches!(x, ClientEvent::LeftField { .. })),
        "an immune (no-op) bounce must log no LeftField; got {evs:?}"
    );
    // The instance is still on the field — the bounce was a no-op.
    assert!(e.committed().players[0].battle.iter().any(|i| i.iid == 2));
}

#[test]
fn reveal_top_n_emits_revealed() {
    let reg = Registry::new(vec![&REVEAL, &DUMMY]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "RVL"));
    // Deck tail = the top: "RC" is the very top, "RB" next (top→bottom = RC, RB).
    g.players[0].deck = vec!["RA".into(), "RB".into(), "RC".into()];
    let evs = run_main(&reg, g);
    assert!(
        evs.iter().any(|x| matches!(
            x,
            ClientEvent::Revealed { player: 0, cards } if cards == &vec!["RC".to_string(), "RB".to_string()]
        )),
        "expected Revealed(p0, [RC, RB] top→bottom); got {evs:?}"
    );
}

#[test]
fn dedigivolve_emits_stack_trashed() {
    let reg = Registry::new(vec![&DEDIGI, &DUMMY, &BIG]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "DDG"));
    // iid 2 = a Lv4 "BIG" on top of a Lv3 "DUM": de-digivolve trashes the Lv4 top, leaving DUM.
    let mut stacked = on_field(2, "DUM");
    stacked
        .stack_mut()
        .push(StackCard::up(("BIG".to_string()).into()));
    g.players[0].battle.push(stacked);
    let evs = run_main(&reg, g);
    assert!(
        evs.iter().any(|x| matches!(
            x,
            // The CardRef reads the settled NEW top (DUM); the trashed card is BIG.
            ClientEvent::StackTrashed { card: CardRef { iid: Some(2), card: Some(c) }, cards, de_digivolve: true } if c == "DUM" && cards == &vec!["BIG".to_string()]
        )),
        "expected StackTrashed(new top DUM, [BIG]); got {evs:?}"
    );
}

#[test]
fn field_to_security_emits_left_field() {
    // A separate handler from `return_instance` — covers the LeftField{Security} path.
    let reg = Registry::new(vec![&FIELD_TO_SEC, &DUMMY]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "FTS"));
    g.players[0].battle.push(on_field(2, "DUM"));
    let evs = run_main(&reg, g);
    assert!(
        evs.iter().any(|x| matches!(
            x,
            ClientEvent::LeftField { card: CardRef { iid: Some(2), card: Some(c) }, to: Zone::Security, .. } if c == "DUM"
        )),
        "expected LeftField(DUM iid 2 → Security); got {evs:?}"
    );
}

#[test]
fn trash_bottom_digivolution_emits_stack_trashed() {
    // A separate handler from `DeDigivolve` (trims the BOTTOM, top unchanged).
    let reg = Registry::new(vec![&TRASH_BOTTOM, &DUMMY, &BIG]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "TBD"));
    // iid 2 = a Lv4 "BIG" over a base "DUM": trashing the bottom removes DUM, top stays BIG.
    let mut stacked = on_field(2, "DUM");
    stacked
        .stack_mut()
        .push(StackCard::up(("BIG".to_string()).into()));
    g.players[0].battle.push(stacked);
    let evs = run_main(&reg, g);
    assert!(
        evs.iter().any(|x| matches!(
            x,
            ClientEvent::StackTrashed { card: CardRef { iid: Some(2), card: Some(c) }, cards, de_digivolve: false } if c == "BIG" && cards == &vec!["DUM".to_string()]
        )),
        "expected StackTrashed(top BIG, [DUM]); got {evs:?}"
    );
}

#[test]
fn return_hand_to_deck_top_emits_moved() {
    // Regression for a lens finding: a hand→deck-top move was silent. It now logs a
    // count-only Moved (the deck top is hidden, so the card is not named).
    let reg = Registry::new(vec![&RET_HAND_TOP, &DUMMY]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "RHT"));
    g.players[0].hand = vec!["DUM".into()];
    let evs = run_main(&reg, g);
    assert!(
        evs.iter().any(|x| matches!(
            x,
            ClientEvent::Moved { player: 0, from: Zone::Hand, to: Zone::DeckTop, cards, .. } if cards == &vec![None]
        )),
        "expected Moved(p0, Hand → DeckTop, [hidden]); got {evs:?}"
    );
}
