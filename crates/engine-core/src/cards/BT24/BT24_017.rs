//! BT24-017 Medusamon（メデューサモン） — Digimon / Red / Lv.6 / DP 11000 / play 11 / Mega / Virus /
//!   [Dragonkin]/[LIBERATOR].
//! Digivolve: Red Lv.5: Cost 3.
//! [Effect]
//!   ＜Raid＞ ＜Progress＞ ＜Piercing＞
//!   [When Digivolving] Delete 1 of your opponent's lowest DP Digimon. Then, by returning 2 cards
//!   from their trash to the bottom of the deck, they play 2 [Petrification] Tokens.
//!   (Digimon/white/3000 DP/[Your Turn] This Digimon can't suspend. [On Deletion] Trash your top
//!   security card.) After, this Digimon gets +2000 DP for each of your opponent's Digimon until
//!   their turn ends.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q5589, Q5590, Q5591, Q5592, Q5593, Q5594, Q5595, Q6027, §15-15-3.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_017::DELETE_PICK;
use crate::decision::prompt::catalog::bt24_017::RETURN_GATE;
use crate::decision::prompt::catalog::bt24_017::RETURN_PICK;

/// `[When Digivolving]`: delete the lowest-DP opponent; then (by returning 2 of their trash to
/// their deck bottom) they play 2 [Petrification] Tokens; after (cost met), +2000 DP per
/// opponent Digimon until their turn ends.
static WHEN_DIGIVOLVING_STAGES: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        let mut ops: Vec<Op> = Vec::new();

        // 1) MANDATORY: delete 1 opponent Digimon with the lowest EFFECTIVE DP (pick among ties).
        let opps = ctx.all_digimons(Filter::opponent_digimon());
        if !opps.is_empty() {
            // Ruling 57 invariant A: `filter_map` first — a DP-LESS Digimon has no DP to be lowest
            // with (§2-5-3 / Q6480), and with no DP-bearing candidate there is no lowest at all.
            let min_dp = CardNumber::lowest(opps.iter().map(|i| ctx.dp(i)));
            if min_dp.exists() {
                let lowest: Vec<Iid> = opps
                    .iter()
                    .filter(|&i| ctx.dp(i) == min_dp)
                    .cloned()
                    .collect();
                if let Some(target) = ctx
                    .pick_from_iids_prompt(lowest, 1, 1, &DELETE_PICK)?
                    .first()
                    .cloned()
                {
                    ops.push(Op::Delete { iid: target });
                }
            }
        }

        Ok(ops)
    },
    next: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&RETURN_GATE),
        payment: CostPlan::One(CostPart::ReturnTrashToDeck {
            opponent: true,
            accept: |_| true,
            count: CostCardCount::Exact(2),
            auto_all: false,
            prompt: &RETURN_PICK,
            position: CostPlacementPosition::Bottom,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let opp = 1 - ctx.controller;
            let me = ctx.self_iid.clone();
            // "they play 2 [Petrification] Tokens" — played as the OPPONENT's Digimon (Q5594).
            Ok(Outcome::then_sequence(
                vec![Op::CreateToken {
                    player: opp,
                    token: "BT21-Petrification-Token".into(),
                    count: 2,
                }],
                move |ctx, _applied| {
                    // "After" (Q5591): +2000 DP for each opponent Digimon until their turn ends,
                    // counted on the board the tokens joined.
                    let Some(me) = me else {
                        return Ok(Outcome::Nothing);
                    };
                    let count = ctx.all_digimons(Filter::opponent_digimon()).len() as i32;
                    if count == 0 {
                        return Ok(Outcome::Nothing);
                    }
                    Ok(Outcome::Sequence(vec![Op::ModifyDp {
                        iid: me,
                        delta: 2000 * count,
                        duration: until_their_turn_end(ctx),
                    }]))
                },
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT24-017",
    name: "メデューサモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DRAGONKIN, crate::TypeTrait::LIBERATOR],
    properties: &[Property::Raid, Property::Progress, Property::Piercing],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] Delete 1 of your opponent's lowest DP Digimon. Then, by returning 2 cards from their trash to the bottom of the deck, they play 2 [Petrification] Tokens. (Digimon/white/3000 DP/[Your Turn] This Digimon can't suspend. [On Deletion] Trash your top security card.) After, this Digimon gets +2000 DP for each of your opponent's Digimon until their turn ends.",
            "【進化時】最もDPの低い相手のデジモン1体を消滅させる。その後、相手のトラッシュから、カード2枚をデッキの下に戻すことで、相手は「石化」（デジモン・白・DP3000・【自分のターン】このデジモンはレストできない。【消滅時】自分のセキュリティを上から1枚破棄する。）トークン2体を登場させる。さらに、相手のターン終了まで、相手のデジモン1体ごとに、このデジモンをDP+2000。",
            "【進化時】消滅對方1隻DP值最低的數碼寶貝。之後，從對方廢卡區中，將2張卡片放回卡組下面，對方使2隻「石化」（數碼寶貝・白・DP3000・【我方回合】此數碼寶貝無法休息。【消滅時】從我方安全區最上面廢除1張卡片。）的指示物登場。而且，在對方回合結束前，對方每有1隻數碼寶貝，此數碼寶貝的DP值+2000。",
            "【进化时】消灭对方1只DP最低的数码宝贝。此后，可从对方的废弃区中，将2张卡牌放回到其卡组的最下方，且对方登场2只“石化”（数码宝贝·白色·DP3000·【我方的回合】此数码宝贝无法转换为休息状态。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenDigivolving,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &WHEN_DIGIVOLVING_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP_LOW: CardDef = CardDef {
        number: "T-LOW",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_HIGH: CardDef = CardDef {
        number: "T-HIGH",
        name: "Highmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 30;
        g
    }

    // The full [When Digivolving] chain: delete the lowest, pay the 2-card trash return, the
    // opponent plays 2 tokens, and Medusamon gets +2000 per opponent Digimon (1 survivor + 2
    // tokens = +6000).
    #[test]
    fn when_digivolving_full_chain() {
        let token = crate::cards::card("BT21-Petrification-Token").expect("token registered");
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP_LOW, &OPP_HIGH, &FILLER, token]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-S5"]));
        g.players[0].hand = vec!["BT24-017".into()];
        g.players[0].deck = vec!["T-S5".into(); 3];
        g.players[1].battle.push(inst(10, &["T-LOW"])); // 2000 — the lowest
        g.players[1].battle.push(inst(11, &["T-HIGH"])); // 11000 — survives
        g.players[1].trash = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert!(
                        e.game().players[1].trash.iter().any(|c| c == "T-LOW"),
                        "the delete lands before selecting the return cost"
                    );
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "only the tied-lowest is offered");
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Iids(vec![10]),
                    )
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]))
                }
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the lowest was deleted"
        );
        // Trash: 3 pre-existing − 2 returned + the freshly-deleted T-LOW = 2.
        assert_eq!(
            c.players[1].trash.len(),
            2,
            "2 of the 3 pre-existing trash cards returned"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-LOW"),
            "the deleted card landed in trash"
        );
        assert_eq!(c.players[1].deck.len(), 2, "…to the bottom of their deck");
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .filter(|i| i.stack_top().map(String::as_str) == Some("BT21-Petrification-Token"))
                .count(),
            2,
            "the opponent played 2 [Petrification] Tokens"
        );
        // +2000 × (1 surviving opponent + 2 tokens) = +6000 on the printed 11000.
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            17000,
            "the After DP bonus counts 3"
        );
    }

    // Declining the by-gate: the mandatory delete still happens, but no return, no tokens,
    // and NO DP bonus (Q5591).
    #[test]
    fn declined_by_cost_no_tokens_no_dp() {
        let token = crate::cards::card("BT21-Petrification-Token").expect("token registered");
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP_LOW, &FILLER, token]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-S5"]));
        g.players[0].hand = vec!["BT24-017".into()];
        g.players[0].deck = vec!["T-S5".into(); 3];
        g.players[1].battle.push(inst(10, &["T-LOW"]));
        g.players[1].trash = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the by-cost
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the delete is mandatory"
        );
        // Trash: 2 pre-existing (untouched) + the freshly-deleted T-LOW = 3.
        assert_eq!(c.players[1].trash.len(), 3, "no cards returned");
        assert!(
            !c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT21-Petrification-Token")),
            "no tokens"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            11000,
            "no After DP bonus (Q5591)"
        );
    }

    // Q5590: a chosen Digi-Egg routes to the bottom of the EGG deck; the by-condition is still
    // met (tokens + DP fire).
    #[test]
    fn egg_among_returned_goes_to_egg_deck_and_cost_counts() {
        let token = crate::cards::card("BT21-Petrification-Token").expect("token registered");
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP_LOW, &EGG, &FILLER, token]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-S5"]));
        g.players[0].hand = vec!["BT24-017".into()];
        g.players[0].deck = vec!["T-S5".into(); 3];
        g.players[1].battle.push(inst(10, &["T-LOW"]));
        g.players[1].trash = vec!["T-EGG".into(), "T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                // Pick the egg (index 0) + one filler (index 1).
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].egg_deck.first().map(|card| card.as_str()) == Some("T-EGG"),
            "the Digi-Egg went to the BOTTOM of the egg deck (Q5590)"
        );
        assert_eq!(
            c.players[1].deck.len(),
            1,
            "the non-egg card went to the deck bottom"
        );
        // Trash: 3 pre-existing − 2 returned + the freshly-deleted T-LOW = 2.
        assert_eq!(
            c.players[1].trash.len(),
            2,
            "both chosen cards left the trash"
        );
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .filter(|i| i.stack_top().map(String::as_str) == Some("BT21-Petrification-Token"))
                .count(),
            2,
            "the by-condition still counts as met — 2 tokens"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            15000,
            "+2000 × (0 survivors + 2 tokens)"
        );
    }

    // Q5595: this effect plays one of the CONTROLLER's cards, so a lock aimed at the opponent
    // does not stop the tokens even though the text says they play them.
    #[test]
    fn a_lock_on_the_opponent_does_not_stop_the_token() {
        let token = crate::cards::card("BT21-Petrification-Token").expect("token registered");
        let reg = Registry::new(vec![
            &CARD,
            &SRC5,
            &OPP_HIGH,
            &FILLER,
            token,
            crate::cards::card("BT8-097").expect("BT8-097 registered"),
        ]);
        let mut g = base();
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["T-S5"]));
        g.players[0].hand = vec!["BT8-097".into(), "BT24-017".into()];
        g.players[0].deck = vec!["T-S5".into(); 3];
        g.players[1].battle.push(inst(10, &["T-HIGH"])); // 11000 — survives Crimson Blaze
        g.players[1].trash = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let run = |e: &mut Engine, a: Action| {
            let mut r = crate::cards::common::act_with_placement_order(e, a);
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 30 {
                guard += 1;
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        crate::cards::common::resume_with_placement_order(e, Answer::Bool(true))
                    }
                    DecisionKind::ChooseDigimon { .. } => {
                        crate::cards::common::resume_with_placement_order(e, Answer::Iids(vec![10]))
                    }
                    DecisionKind::ChooseCards { .. } => {
                        crate::cards::common::resume_with_placement_order(
                            e,
                            Answer::Indices(vec![0, 1]),
                        )
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        crate::cards::common::resume_with_placement_order(
                            e,
                            Answer::Number(options.len() as i32),
                        )
                    }
                    _ => crate::cards::common::resume_with_placement_order(e, Answer::Iids(vec![])),
                };
            }
        };
        run(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
        );
        assert_eq!(
            e.committed().cant_play_digimon_by_effect,
            Some(1),
            "Crimson Blaze locked the opponent, not the token's controller"
        );
        run(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        assert_eq!(
            e.committed().players[1]
                .battle
                .iter()
                .filter(|i| i.stack_top().map(String::as_str) == Some("BT21-Petrification-Token"))
                .count(),
            2,
            "both tokens entered the locked opponent's field"
        );
    }
}
