//! BT8-039 Rapidmon（ラピッドモン） — Yellow/Green Digimon, Lv.4, DP 6000, play cost 6, Armor Form,
//! [Holy Warrior], Vaccine.
//! Digivolve: Yellow/Green Lv.3: Cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve] 3 from [Terriermon]
//!         ＜Armor Purge＞ (When this Digimon would be deleted, you may trash the top card of this
//!           Digimon to prevent that deletion.)
//!         [When Digivolving] Suspend 1 of your opponent's Digimon for each Tamer you have in play.
//!           Then, up to 3 of your opponent's suspended Digimon get -5000 DP for the turn.
//! Inherited: (none)
//! Security: (none)
//!
//! - digivolve: standard "YellowGreen 4 from Lv.3" — a 2-colour card's requirement satisfied by a
//!   Lv.3 source of EITHER colour (§8-1-2-1 OR), so TWO single-colour lines (the ST10-04 convention;
//!   `digivolve_line_ok` ANDs a line's `colors`) — + the [Special Digivolution Condition] "[Digivolve]
//!   3 from [Terriermon]" (§2-3-1-2 EXACT name, alias-aware, colour-agnostic, cost 3).
//! - property: ＜Armor Purge＞ only (no ＜Blocker＞). Printed `Property::ArmorPurge`.
//! - effect[0] `[When Digivolving]` — TWO clauses in one body:
//!   (a) "Suspend 1 of your opponent's Digimon FOR EACH Tamer you have in play" — N = your Tamer
//!   count. A MANDATORY suspend of `min(N, unsuspended opponent Digimon)` (the player picks WHICH
//!   when there are more candidates than N; when N ≥ candidates the pick is forced to all). Each
//!   chosen → `Op::Suspend`. §1-3-3: only currently-UNSUSPENDED opponent Digimon are candidates.
//!   (b) "Then, up to 3 of your opponent's SUSPENDED Digimon get -5000 DP for the turn" — an "up to
//!   3" mass pick (label only, 0..=3). Q1727: the cap is 3 NO MATTER how many Tamers you have
//!   (the suspend count scales with Tamers, the debuff does not). The "suspended" candidate set
//!   is read after the actual suspensions. The subsequent mass DP change does not interleave
//!   rule checks between targets.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_039::DEBUFF_PICK;
use crate::decision::prompt::catalog::bt8_039::SUSPEND_PICK;

/// N = the CONTROLLER's Tamers in play ("each Tamer YOU have in play").
fn your_tamer_count(ctx: &Ctx) -> usize {
    ctx.game
        .battle(ctx.controller)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer())
        })
        .count()
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // (a) Suspend 1 opponent Digimon per Tamer you have. Mandatory: pick exactly min(N, candidates).
    let n = your_tamer_count(ctx);
    let unsuspended = ctx.all_digimons(Filter::opponent_digimon().suspended(false));
    if n > 0 && !unsuspended.is_empty() {
        let cap = n.min(unsuspended.len()) as u8;
        let picks = ctx.pick_from_iids_prompt(unsuspended, cap, cap, &SUSPEND_PICK)?;
        let batch_targets = picks;
        ops.extend(
            Simultaneous::Suspend {
                targets: batch_targets,
            }
            .into_ops(),
        );
    }
    if ops.is_empty() {
        debuff_suspended(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| debuff_suspended(ctx)))
    }
}

fn debuff_suspended(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    let suspended_cands = ctx.all_digimons(Filter::opponent_digimon().suspended(true));
    if !suspended_cands.is_empty() {
        let picks = ctx.pick_from_iids_prompt(suspended_cands, 0, 3, &DEBUFF_PICK)?;
        ops.extend(
            Simultaneous::ModifyDp {
                targets: picks,
                delta: -5000,
                duration: Duration::ThisTurn,
            }
            .into_ops(),
        );
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT8-039",
    name: "ラピッドモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Armor,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        // oracle: "YellowGreen 4 from Lv.3" — a Lv.3 source of EITHER colour (§8-1-2-1 OR).
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        // [Special Digivolution Condition] "[Digivolve] 3 from [Terriermon]" — exact-name, colour-agnostic.
        DigivolveReq {
            colors: &[],
            level: None,
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: Some("テリアモン"),
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::HOLY_WARRIOR],
    properties: &[Property::ArmorPurge],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] Suspend 1 of your opponent's Digimon for each Tamer you have in play. Then, up to 3 of your opponent's suspended Digimon get -5000 DP for the turn.",
            "【進化時】自分のテイマー1体ごとに、相手のデジモン1体をレストさせる。その後、このターンの間、レスト状態の相手のデジモン3体までをDP-5000。",
            "【進化時】每有1隻我方的馴獸師，使對方1隻數碼寶貝休息。之後，在這個回合，對方至多3隻休息狀態的數碼寶貝的DP值-5000。",
            "【进化时】我方的场上每存在1张驯兽师，将对方的1只数码宝贝转换为休息状态。此后，本回合中，对方最多3只休息状态的数码宝贝DP-5000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TERRIERMON: CardDef = CardDef {
        number: "T-TERR",
        name: "テリアモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red], // off-colour so ONLY the exact-name line satisfies
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // With 1 Tamer: suspend 1 opponent Digimon, then -5000 to up to 3 suspended (the just-suspended
    // one is a debuff candidate).
    #[test]
    fn one_tamer_suspends_one_then_debuffs_suspended() {
        let reg = Registry::new(vec![&CARD, &TERRIERMON, &TAMER, &FOE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-TERR"], false)); // Terriermon source
        g.players[0].battle.push(inst(2, &["T-TAM"], false)); // 1 Tamer
        g.players[0].hand = vec!["BT8-039".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // unsuspended foe
        let mut e = Engine::new(g, &reg);
        // Terriermon line (cost 3) is the only satisfied one.
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        // (a) suspend pick: forced to the sole foe (min=max=1).
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Iids(vec![10]));
        // (b) debuff pick: the now-suspended foe is a candidate (up to 3).
        assert!(
            e.game().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended
        );
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Iids(vec![10]));
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "foe suspended"
        );
        assert_eq!(crate::effective_dp(c, &reg, 10), 1000, "6000 - 5000");
    }

    // Synthetic initial restriction, plus an already-rested foe: only actual rest is eligible.
    #[test]
    fn prevented_suspend_is_not_a_debuff_candidate() {
        let reg = Registry::new(vec![&CARD, &TERRIERMON, &TAMER, &FOE, &FILLER]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &[TERRIERMON.number], false));
        g.players[0].battle.push(inst(2, &[TAMER.number], false));
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].deck = vec![FILLER.number.into()];
        let mut blocked = inst(10, &[FOE.number], false);
        blocked.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(blocked);
        g.players[1].battle.push(inst(11, &[FOE.number], true));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10])),
            StepResult::AwaitDecision
        );
        match e.decision().unwrap().kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => assert_eq!(options, &vec![11]),
            other => panic!("expected debuff, got {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Iids(vec![11])), StepResult::Idle);
        assert_eq!(crate::effective_dp(e.committed(), &reg, 10), 6000);
        assert_eq!(crate::effective_dp(e.committed(), &reg, 11), 1000);
    }

    // Q1727: with 2 Tamers, suspend up to 2 — but the -5000 still caps at 3 (here 2 suspended foes,
    // both debuffable). The point: the debuff cap is independent of the Tamer count.
    #[test]
    fn two_tamers_debuff_cap_is_three_q1727() {
        let reg = Registry::new(vec![&CARD, &TERRIERMON, &TAMER, &FOE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-TERR"], false));
        g.players[0].battle.push(inst(2, &["T-TAM"], false)); // Tamer 1
        g.players[0].battle.push(inst(3, &["T-TAM"], false)); // Tamer 2
        g.players[0].hand = vec!["BT8-039".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        g.players[1].battle.push(inst(11, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        // (a) suspend pick: 2 Tamers, 2 candidates → forced min=max=2.
        assert_eq!(r, StepResult::AwaitDecision);
        match e.decision().map(|d| &d.kind) {
            Some(DecisionKind::ChooseDigimon { min, max, .. }) => {
                assert_eq!((*min, *max), (2, 2), "suspend exactly 2 (= Tamer count)");
            }
            other => panic!("expected ChooseDigimon, got {other:?}"),
        }
        r = e.answer_choice(Answer::Iids(vec![10, 11]));
        // (b) debuff pick: cap is 3 even though only 2 candidates exist (Q1727: cap not Tamer-scaled).
        assert_eq!(r, StepResult::AwaitDecision);
        match e.decision().map(|d| &d.kind) {
            Some(DecisionKind::ChooseDigimon { max, .. }) => {
                assert_eq!(*max, 3, "debuff cap = 3 (Q1727)")
            }
            other => panic!("expected ChooseDigimon, got {other:?}"),
        }
        r = e.answer_choice(Answer::Iids(vec![10, 11]));
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 10), 1000);
        assert_eq!(crate::effective_dp(c, &reg, 11), 1000);
    }

    // No Tamers: clause (a) suspends nothing. An ALREADY-suspended opponent Digimon is still a
    // debuff candidate for clause (b).
    #[test]
    fn no_tamers_can_still_debuff_already_suspended() {
        let reg = Registry::new(vec![&CARD, &TERRIERMON, &FOE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-TERR"], false));
        g.players[0].hand = vec!["BT8-039".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], true)); // already suspended
        let mut e = Engine::new(g, &reg);
        // No Tamer → no suspend pick; straight to the debuff pick over the already-suspended foe.
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(DEBUFF_PICK.text().clone()),
            "the first pause is the debuff (no Tamer → no suspend)"
        );
        r = e.answer_choice(Answer::Iids(vec![10]));
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            1000,
            "6000 - 5000"
        );
    }
}
