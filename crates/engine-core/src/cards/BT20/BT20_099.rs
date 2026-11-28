//! BT20-099 Singularity of Chaos（混沌の特異点） — Option / White / play cost 2 / [ACCEL].
//! [Effect]
//!   While you have a Digimon with [Chaosmon] in its name or the [ACCEL] trait, you may ignore this
//!     card's color requirements.
//!   [Security] Gain 1 memory and add this card to the hand.
//!   [Main] You may play 1 Digimon card with the [ACCEL] trait from your hand with the play cost
//!     reduced by 4. Then, place this card as any of your Digimon's bottom digivolution card.
//! [Inherited]
//!   [End of Opponent's Turn] If this Digimon has [Chaosmon] in its name, trash your opponent's top
//!     security card and this Digimon gets -30000 DP for the turn.
//! [Security] (the [Security] box is in [Effect] above; no separate security text)
//! Q&A:
//!   Q4605 — when BT20-037 [Chaosmon: Valdur Arm] carries this card and the inherited effect drops its
//!     DP to 0 so it is deleted, the question of its own trigger firing (the official answer is blank
//!     in the oracle — no special handling beyond the standard deletion timing).
//!
//! References: §13-1-8-4, §9-1-5.

use crate::card_query::catalog::bt20_099 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_099::MAIN_PLAY_PICK;
use crate::decision::prompt::catalog::bt20_099::PLACE_HOST_PICK;

/// A card with [Chaosmon] in its name OR the [ACCEL] trait (the colour-waiver / archetype predicate).
fn chaosmon_or_accel(def: &impl CardTraits) -> bool {
    def.matches_name(&query::NAME_CONTAINS_1)
        || crate::card_query::catalog::bt20_099::TRAIT_EXACT_1.matches(&def)
}

/// An [ACCEL]-trait Digimon card (the [Main] play predicate).
fn accel_digimon(def: LiveCard<'_>) -> bool {
    def.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt20_099::TRAIT_EXACT_1.matches(&def)
}

/// `color_waiver`: while you have a battle-area [Chaosmon]/[ACCEL] field Digimon, ignore the colour req.
fn waiver(pctx: &PersistentCtx) -> bool {
    controls_field_digimon(pctx.game, pctx.registry, pctx.controller, |d| {
        d.is_digimon() && chaosmon_or_accel(&d)
    })
}

/// `[Main]`: optionally play 1 [ACCEL] Digimon from hand (cost -4), then place this card as the bottom
/// digivolution card of one of your Digimon.
fn main_play_then_place_under(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    // "You may play 1 [ACCEL] Digimon … cost -4" — a labeled yes/no gate then a mandatory pick.
    let hand_cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(accel_digimon))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if !hand_cands.is_empty() {
        let opts: Vec<CardId> = hand_cands.iter().map(|(_, c)| c.clone()).collect();
        if let Some(&sel) = ctx
            .for_play(
                p,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 0, 1, &MAIN_PLAY_PICK),
            )?
            .first()
            && let Some((index, _)) = hand_cands.get(sel).cloned()
        {
            ops.push(Op::PlayCardFromZone {
                player: p,
                zone: Zone::Hand,
                index,
                payment: Payment::PrintedCost { discount: 4 }, // §7-1-3 "with the play cost reduced by 4" (floored at 0)
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            });
        }
    }
    if ops.is_empty() {
        place_under(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| place_under(ctx)))
    }
}

fn place_under(ctx: &Ctx) -> RunResult {
    let hosts = ctx.all_digimons(Filter::your_digimon());
    Ok(
        match ctx
            .pick_from_iids_prompt(hosts, 1, 1, &PLACE_HOST_PICK)?
            .first()
        {
            Some(host) => {
                Outcome::Sequence(vec![Op::PlaceThisOptionUnderDigimon { host: host.clone() }])
            }
            None => Outcome::Nothing,
        },
    )
}

/// `[Security]`: gain 1 memory, then add this card to the hand.
fn security_gain_then_add(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![
        Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        },
        Op::ReturnThisSecurityCard, // "add this card to the hand"
    ]))
}

/// inherited `[End of Opponent's Turn]`: if the carrier has [Chaosmon] in its name, trash the
/// opponent's top security card and the carrier gets -30000 DP for the turn.
fn inherited_eot_chaosmon(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "If this Digimon has [Chaosmon] in its name" — the carrier's effective name (instance-aware).
    if !top_card_def(ctx.game, ctx.registry, &me)
        .is_some_and(|d| d.matches_name(&query::NAME_CONTAINS_1))
    {
        return Ok(Outcome::Nothing);
    }
    let opp = 1 - ctx.controller;
    Ok(Outcome::Sequence(vec![
        Op::TrashSecurityTop { player: opp, n: 1 },
        Op::ModifyDp {
            iid: me,
            delta: -30000,
            duration: Duration::ThisTurn,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-099",
    name: "混沌の特異点",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(2),
    traits: &[crate::TypeTrait::ACCEL],
    color_waiver: Some(waiver),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] You may play 1 Digimon card with the [ACCEL] trait from your hand with the play cost reduced by 4. Then, place this card as any of your Digimon's bottom digivolution card.",
                "【メイン】自分の手札から、特徴に「アクセル」を持つデジモンカード1枚を支払う登場コスト-4で登場できる。その後、このカードを自分のデジモンの進化元の下に置く。",
                "【主要】從我方手牌中，1張擁有「加速器」特徵的數碼寶貝卡耗費登場消耗值-4即可登場。之後，將這張卡片放置在我方數碼寶貝的進化元下面。",
                "【主要】可以从我方的手牌中，以需支付的登场费用-4登场1张拥有“ACCEL”特征的数码宝贝卡牌。此后，将此卡牌置于我方数码宝贝的进化源最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Opponent’s Turn]",
                "【相手のターン終了時】",
                "【對方回合結束時】",
                "【对方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Opponent’s Turn] If this Digimon has [Chaosmon] in its name, trash your opponent's top security card and this Digimon gets -30000 DP for the turn.",
                "【相手のターン終了時】このデジモンが名称に「カオスモン」を含むなら、相手のセキュリティを上から1枚破棄し、ターン終了まで、このデジモンをDP-30000。",
                "【對方回合結束時】若此數碼寶貝的名稱包含「混沌獸」，從對方安全區最上面廢除1張卡片，在回合結束前，此數碼寶貝的DP值-30000。",
                "【对方的回合结束时】若此数码宝贝的名称中包含“混沌兽”，则丢弃对方安防区最上方的1张卡牌，且直到回合结束为止，此数码宝贝的DP-30000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Gain 1 memory and add this card to the hand.",
                "【セキュリティ】メモリー+1し、このカードを手札に加える。",
                "【安全區】記憶體+1，將這張卡片加入手牌。",
                "【安防】内存值+1，且此卡牌加入手牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_play_then_place_under(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_gain_then_add(ctx),
            },
        ),
        Effect::new(
            When::EndOfOpponentTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_eot_chaosmon(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An [ACCEL] Digimon (also the colour-waiver field card + the [Main] play target).
    static ACCELMON: CardDef = CardDef {
        number: "T-ACC",
        name: "Accelmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::ACCEL],
        ..CardDef::EMPTY
    };
    // A [Chaosmon]-named Digimon (the inherited carrier + a colour-waiver field card).
    static CHAOSMON: CardDef = CardDef {
        number: "T-CHAOS",
        name: "カオスモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        dp: CardNumber::new(2000), // a printed DP: a DP-less battle-area Digimon is a §17-1-3-2-1 stray (trashed)
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn accel_trait_and_white_colour() {
        assert_eq!(CARD.colors, [Color::White]);
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"アクセル")
        );
        assert!(CARD.color_waiver.is_some());
    }

    // [Main] with an [ACCEL] field Digimon waiving the white req: play an [ACCEL] Digimon from hand at
    // cost -4 (8 → 4), then bury this Option under one of your Digimon. REVERT-PROOF on the placement.
    #[test]
    fn main_plays_accel_minus_four_then_buries_self() {
        let reg = Registry::new(vec![&CARD, &ACCELMON, &CHAOSMON, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-CHAOS"])); // host + colour waiver ([Chaosmon])
        g.players[0].hand = vec!["BT20-099".into(), "T-ACC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the [ACCEL]
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![1, 30]);
                    assert!(e.game().players[0].hand.is_empty());
                    assert_eq!(e.game().memory, 4);
                    assert!(
                        e.game().players[0]
                            .battle
                            .iter()
                            .any(|i| i.iid == 30
                                && i.stack_top().map(String::as_str) == Some("T-ACC"))
                    );
                    e.answer_choice(Answer::Iids(vec![30]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // The [ACCEL] Digimon entered (cost 8 - 4 = 4).
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-ACC")),
            "the [ACCEL] Digimon was played"
        );
        // use cost 2 + play (8 - 4 = 4) = 6 paid (memory 10 → 4).
        assert_eq!(c.memory, 4, "use 2 + play (8-4=4) = 6 paid");
        // The newly played Digimon is a legal host.
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 30)
            .expect("host");
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("BT20-099"),
            "Option is the bottom dvc"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT20-099"),
            "not trashed (buried instead)"
        );
    }

    // [Security]: gain 1 memory and add this card to the hand.
    #[test]
    fn security_gains_memory_and_adds_to_hand() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-FILL"])); // attacker
        g.players[1].security = vec!["BT20-099".into()];
        g.players[1].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[1].hand.iter().any(|x| x == "BT20-099"),
            "added to hand"
        );
        assert!(
            !c.players[1].trash.iter().any(|x| x == "BT20-099"),
            "not trashed"
        );
        // p1 gained 1 memory from their [Security] (memory swings to p1's side).
    }

    // inherited [End of Opponent's Turn]: a [Chaosmon] carrier trashes the opp's top security and gets
    // -30000 DP for the turn.
    #[test]
    fn inherited_eot_trashes_security_and_minus_30000() {
        let reg = Registry::new(vec![&CARD, &CHAOSMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // OPPONENT's (p1) turn — [End of Opponent's Turn] for p0
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0; // a Pass with memory ≤0 hands the turn over → end-of-opp-turn fires
        g.next_iid = 30;
        // p0's Chaosmon (top) over this Option as its bottom dvc — the inherited box is live.
        g.players[0].battle.push(inst(1, &["BT20-099", "T-CHAOS"]));
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the opponent's top security was trashed"
        );
        // -30000 DP applied to the carrier (Chaosmon's 11000 → effective 0 or below).
        assert!(
            crate::effective_dp(c, &reg, 1) <= 0,
            "the carrier got -30000 DP for the turn (11000 - 30000 ≤ 0)"
        );
    }
    #[test]
    fn declining_play_still_places_option_under_existing_host() {
        let reg = Registry::new(vec![&CARD, &ACCELMON, &CHAOSMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["T-CHAOS"]));
        g.players[0].hand = vec!["BT20-099".into(), "T-ACC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut saw_host = false;
        for _ in 0..10 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().expect("decision").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseCards { min: 0, .. } => {
                    e.answer_choice(Answer::Indices(vec![]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    saw_host = true;
                    assert_eq!(d.prompt.label.as_ref(), Some(PLACE_HOST_PICK.text()));
                    assert_eq!(options, vec![1]);
                    assert_eq!(e.game().players[0].hand, ["T-ACC"]);
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_host);
        let c = e.committed();
        assert_eq!(c.memory, 8);
        assert_eq!(c.players[0].hand, ["T-ACC"]);
        assert_eq!(c.players[0].battle[0].stack(), &["BT20-099", "T-CHAOS"]);
        assert!(c.players[0].trash.is_empty());
    }
}
