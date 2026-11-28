//! EX11-010 MasterTyrannomon（マスターティラノモン） — Digimon / Red·Green / Lv.5 / DP 7000 / play cost 8 / Ultimate /
//!   Vaccine / [Dinosaur]/[LIBERATOR].
//! Digivolve: Red/Green Lv.4: Cost 4 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.4 w/[Dinosaur] trait: Cost 3.
//! [Effect]
//!   ＜Security A. +1＞ ＜Fortitude＞
//!   [On Play] [When Digivolving] You may suspend 1 Digimon. Then, if this Digimon is suspended, it
//!     gets +4000 DP until your opponent's turn ends.
//! [Inherited Effect]
//!   ＜Security A. +1＞ (This Digimon checks 1 additional security card.)
//! [Security] (none)
//! Q&A:
//!   Q5795 — the [On Play] [When Digivolving] "you may suspend 1 Digimon" may target EITHER player's
//!     Digimon.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_010::SUSPEND_PICK;

/// `[On Play]`/`[When Digivolving]`: you may suspend 1 Digimon (either side); then, if this Digimon
/// is suspended, it gets +4000 DP until your opponent's turn ends.
fn on_play_suspend_then_pump(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops: Vec<Op> = Vec::new();
    let cands = ctx.all_digimons(Filter::any_digimon());
    if !cands.is_empty()
        && let Some(iid) = ctx
            .pick_from_iids_prompt(cands, 0, 1, &SUSPEND_PICK)?
            .first()
            .cloned()
    {
        ops.push(Op::Suspend { iid });
    }
    let pump = move |ctx: &Ctx| {
        Ok(if is_suspended(ctx.game, me.clone()) {
            Outcome::Sequence(vec![Op::ModifyDp {
                iid: me,
                delta: 4000,
                duration: until_their_turn_end(ctx),
            }])
        } else {
            Outcome::Nothing
        })
    };
    Ok(if ops.is_empty() {
        pump(ctx)?
    } else {
        Outcome::then_sequence(ops, move |ctx, _| pump(ctx))
    })
}

pub static CARD: CardDef = CardDef {
    number: "EX11-010",
    name: "マスターティラノモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        // §4-24: the printed Red/Green Lv.4 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Dinosaur] trait: Cost 3 (no colour gate).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["恐竜型"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DINOSAUR, crate::TypeTrait::LIBERATOR],
    properties: &[Property::SecurityAttack(1), Property::Fortitude],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] You may suspend 1 Digimon. Then, if this Digimon is suspended, it gets +4000 DP until your opponent's turn ends.",
            "【登場時】【進化時】デジモン1体をレストできる。その後、このデジモンがレスト状態なら、相手のターン終了まで、このデジモンをDP+4000。",
            "【登場時】【進化時】可使1隻數碼寶貝休息。之後，若此數碼寶貝為休息狀態，在對方回合結束前，此數碼寶貝的DP值+4000。",
            "【登场时】【进化时】可以将1只数码宝贝转换为休息状态。此后，若此数码宝贝处于休息状态，则直到对方的回合结束为止，此数码宝贝的DP+4000。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_suspend_then_pump(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_suspend_then_pump(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        // Inherited ＜Security A. +1＞: the checker checks 1 additional security card while buried.
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC4: CardDef = CardDef {
        number: "T-S4",
        name: "Src4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DINOSAUR],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TOP6: CardDef = CardDef {
        number: "T-TOP6",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [On Play] engine-driven: suspend SELF (the freshly-played instance, a legal target per Q5795
    // "either player's Digimon") → then self is suspended → +4000 DP until opponent's turn ends.
    #[test]
    fn on_play_engine_suspend_self_then_pumps_4000() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10; // above the play cost (8)
        g.next_iid = 40; // the played MasterTyrannomon gets iid 40, deterministically
        g.players[0].hand = vec!["EX11-010".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Bool(true), Answer::Iids(vec![40])], // suspend self
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 40)
            .expect("MasterTyrannomon is on the field");
        assert!(me.suspended, "self-suspended by its own [On Play]");
        assert_eq!(
            crate::effective_dp(c, &reg, 40),
            11000,
            "self-suspended → +4000 DP (7000 printed + 4000) until opponent's turn ends"
        );
    }

    // [When Digivolving] engine-driven: the digivolve source was ALREADY suspended before
    // digivolving; declining the optional suspend still pumps +4000 (self is suspended regardless).
    #[test]
    fn when_digivolving_engine_already_suspended_self_pumps_even_when_declining() {
        let reg = Registry::new(vec![&CARD, &SRC4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10; // above the digivolve cost (4)
        g.next_iid = 40;
        g.players[0].hand = vec!["EX11-010".into()];
        g.players[0].battle.push(inst(1, &["T-S4"], true)); // the digivolve source, ALREADY suspended
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                // T-S4 is BOTH Red AND [Dinosaur]-trait, so it matches two digivolve lines (the
                // printed Red:4 line and the SDC [Dinosaur]:3 line) — the engine asks which cost
                // to pay before anything else. Either is fine; this test doesn't assert on memory.
                Answer::Number(0),
                Answer::Iids(vec![]), // decline the optional suspend
            ],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the digivolved instance is still on the board");
        assert!(me.suspended, "the digivolve source stayed suspended");
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            11000,
            "already-suspended self pumps +4000 (7000 + 4000) even though the gate was declined"
        );
    }

    // "Then, if THIS Digimon is suspended" — suspending the OPPONENT (legal per Q5795) leaves self
    // unsuspended, so the +4000 does NOT apply. Same board and same gate answer as the self-suspend
    // sibling; only the picked target differs, and the DP is asserted EXACTLY, so an unconditional
    // pump cannot hide behind "nothing visibly happened".
    // REVERT-PROOF: hardcode `self_chosen = true` and this reads 11000 instead of 7000.
    #[test]
    fn suspend_opponent_no_pump() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10; // above the play cost (8)
        g.next_iid = 40; // the played MasterTyrannomon gets iid 40
        g.players[0].hand = vec!["EX11-010".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Bool(true), Answer::Iids(vec![10])], // suspend the OPPONENT, not self
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "Q5795: the opponent's Digimon is a legal target and was suspended"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 40)
            .expect("MasterTyrannomon is on the field");
        assert!(!me.suspended, "self was never suspended");
        assert_eq!(
            crate::effective_dp(c, &reg, 40),
            7000,
            "self is not suspended → the printed 7000 stands, no +4000"
        );
    }

    // Inherited ＜Security A. +1＞: the buried MasterTyrannomon grants the checker SecurityAttack(1).
    #[test]
    fn inherited_security_attack_plus_one() {
        let reg = Registry::new(vec![&CARD, &TOP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["EX11-010", "T-TOP6"], false));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1),
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "inherited ＜Security A. +1＞ from the buried MasterTyrannomon"
        );
    }
    #[test]
    fn security_played_master_tyrannomon_dp_ends_this_opponent_turn() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let game = witness::kaiser_game(owner, "EX11-010", "ST1-11");
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                witness::kaiser_play(&mut engine, &registry),
                StepResult::AwaitDecision
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![100])),
                StepResult::Idle
            );
            assert!(
                engine.game().players[owner]
                    .battle
                    .iter()
                    .find(|i| i.iid == 100)
                    .unwrap()
                    .suspended
            );
            assert_eq!(crate::effective_dp(engine.game(), &registry, 100), 11000);
            assert_eq!(
                witness::act(&mut engine, &registry, Action::Pass),
                StepResult::Idle
            );
            assert_eq!(
                crate::effective_dp(engine.game(), &registry, 100),
                7000,
                "the current opponent turn has ended"
            );
        }
    }
}
