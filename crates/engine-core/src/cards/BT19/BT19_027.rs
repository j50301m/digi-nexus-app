//! BT19-027 Ryugumon（リュウグウモン） — Digimon / Blue / Lv.6 / DP 12000 / play 12 / Mega / Data / [Mollusk]/[LIBERATOR].
//! Digivolve: Blue Lv.5: Cost 4.
//! [Effect]
//!   ＜Decode (Blue Lv.5)＞ (When this Digimon would leave the battle area other than in battle, you
//!     may play 1 level 5 blue Digimon card from its digivolution cards without paying the cost.)
//!   [When Digivolving] You may play 1 level 4 or lower blue Digimon card from this Digimon's
//!     digivolution cards without paying the cost.
//!   [End of Your Turn] [Once Per Turn] By returning 1 of your Digimon to the bottom of the deck,
//!     return 1 of your opponent's Digimon with as high or lower a level as it to the bottom of the deck.
//!   (Rule) Trait: Has [Aquatic] Type.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q3082, Q3083, Q3086, §15-7, §15-7-5, §16.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_027::DECODE_GATE;
use crate::decision::prompt::catalog::bt19_027::DECODE_PICK;
use crate::decision::prompt::catalog::bt19_027::EOYT_GATE;
use crate::decision::prompt::catalog::bt19_027::EOYT_OPP_PICK;
use crate::decision::prompt::catalog::bt19_027::EOYT_OWN_PICK;
use crate::decision::prompt::catalog::bt19_027::WHEN_DIGI_GATE;
use crate::decision::prompt::catalog::bt19_027::WHEN_DIGI_PICK;

/// Play 1 Digimon matching `accept` from `me`'s own digivolution cards (strictly below the top) for
/// free, behind a labeled yes/no `gate`, then a labeled `pick`. The BT13-040 ＜Decode＞-shape play.
fn play_from_own_digivolution(
    ctx: &ActivationCtx,
    me: Iid,
    accept: fn(LiveCard<'_>) -> bool,
    gate: &PromptRef,
    pick: &PromptRef,
) -> RunResult {
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    let cands: Vec<(usize, CardId)> = inst
        .under_cards_with_ids(ctx.registry)
        .filter(|(_, _source_id, d)| accept(*d))
        .map(|(i, source_id, _d)| (i, source_id.to_string()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(gate, |ctx| {
        let locations: Vec<_> = cands
            .iter()
            .map(|(position, _)| (me.clone(), *position))
            .collect();
        let Some(selected) = ctx
            .for_play(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_locations_prompt(&locations, (1, 1), pick),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };

        Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsDigimon {
            card: selected,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// A level-5 blue Digimon card (the ＜Decode (Blue Lv.5)＞ target).
fn blue_lv5_digimon(d: LiveCard<'_>) -> bool {
    d.is_digimon_card()
        && d.printed_colors().contains(&Color::Blue)
        && d.printed_level().equal_to(5)
}
/// A level-4-or-lower blue Digimon card (the `[When Digivolving]` target).
fn blue_le4_digimon(d: LiveCard<'_>) -> bool {
    d.is_digimon_card()
        && d.printed_colors().contains(&Color::Blue)
        && d.printed_level().matches(|l| l <= 4)
}

/// ＜Decode (Blue Lv.5)＞: `When::WouldLeaveSelf`, gated "other than in battle".
fn decode(ctx: &ActivationCtx) -> RunResult {
    let Event::WouldLeave { iid, battle, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if battle {
        return Ok(Outcome::Nothing); // "other than in battle"
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if iid != me {
        return Ok(Outcome::Nothing); // self-keyed
    }
    play_from_own_digivolution(ctx, me, blue_lv5_digimon, &DECODE_GATE, &DECODE_PICK)
}

/// [When Digivolving]: play 1 ≤Lv4 blue Digimon from this card's own digivolution cards free.
fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    play_from_own_digivolution(ctx, me, blue_le4_digimon, &WHEN_DIGI_GATE, &WHEN_DIGI_PICK)
}

/// [End of Your Turn][OPT]: return 1 of your Digimon to deck bottom → return 1 opp Digimon of ≤ that
/// level to deck bottom.
static END_OF_YOUR_TURN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.game.turn() == ctx.controller,
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&EOYT_GATE),
        payment: CostPlan::One(CostPart::ReturnFieldToDeckBottom {
            may_decline: false,
            candidates: |ctx| ctx.all_digimons(Filter::your_digimon()),
            prompt: &EOYT_OWN_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, input| {
            let Some(paid) = input.paid() else {
                return Ok(Outcome::Nothing);
            };
            let Some(target) = paid.field_target(0) else {
                return Ok(Outcome::Nothing);
            };
            let Some(facts) = paid.applied().departed_card(target) else {
                return Ok(Outcome::Nothing);
            };
            let own_level = facts.level();
            // "return 1 opponent Digimon with as high or lower a level as it" — mandatory when one
            // exists. Ruling 57 invariant A: if the card paid as the cost has NO level, there is no
            // "as high or lower a level as it" to compare against, so nothing qualifies.
            let lv = own_level;
            if !lv.exists() {
                return Ok(Outcome::Nothing);
            };
            let opp_targets = ctx.all_digimons(Filter::opponent_digimon().max_level(lv));
            if opp_targets.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(opp_pick) = ctx
                .pick_from_iids_prompt(opp_targets, 1, 1, &EOYT_OPP_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
                iid: opp_pick,
                top: false,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT19-027",
    name: "リュウグウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MOLLUSK, crate::TypeTrait::LIBERATOR],
    // (Rule) Trait: always also treated as having the [Aquatic] type (Q3082/Q3086).
    rule_traits: &["水棲型"],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] You may play 1 level 4 or lower blue Digimon card from this Digimon's digivolution cards without paying the cost.",
                "【進化時】このデジモンの進化元から、青のLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【進化時】從此數碼寶貝的進化元中，1張藍色Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【进化时】可以从此数码宝贝的进化源中，不支付费用登场1张等级不高于Lv.4的蓝色数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] By returning 1 of your Digimon to the bottom of the deck, return 1 of your opponent's Digimon with as high or lower a level as it to the bottom of the deck.",
                "【自分のターン終了時】[ターンに1回]自分のデジモン1体をデッキの下に戻すことで、戻したデジモンのLv.以下の相手のデジモン1体をデッキの下に戻す。",
                "【我方回合結束時】［每回合1次］將我方1隻數碼寶貝放回卡組下面，並將對方1隻Lv.低於等於放回的數碼寶貝的數碼寶貝放回卡組下面。",
                "【我方的回合结束时】[每回合1次]可将我方的1只数码宝贝放回到卡组最下方，并将对方1只Lv.数值不高于被放回数码宝贝Lv.数值的数码宝贝放回到其卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Decode (Blue Lv.5)＞ (When this Digimon would leave the battle area other than in battle, you may play 1 level 5 blue Digimon card from its digivolution cards without paying the cost.)",
                "≪デコード《青Lv.5》≫（このデジモンがバトル以外でバトルエリアを離れるとき、このデジモンの進化元から、青のLv.5のデジモンカード1枚をコストを支払わずに登場できる）",
                "《解碼《藍Lv.5》》（此數碼寶貝因對戰以外的原因離開戰鬥區時，從此數碼寶貝的進化元中，1張藍色Lv.5的數碼寶貝卡不需耗費消耗值即可登場）",
                "≪解码《蓝色Lv.5》≫（当此数码宝贝因战斗以外的方式将要离开战斗区时，可以从此数码宝贝的进化源中，不支付费用登场1张Lv.5的蓝色数码宝贝卡牌）",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| decode(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::staged(
            When::EndOfTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &END_OF_YOUR_TURN_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    static BLUE5: CardDef = CardDef {
        number: "T-B5",
        name: "Blue5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static BLUE3: CardDef = CardDef {
        number: "T-B3",
        name: "Blue3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP6: CardDef = CardDef {
        number: "T-O6",
        name: "Opp6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static OPP_DEL: CardDef = CardDef {
        number: "T-OD",
        name: "OppDel",
        card_type: CardType::Option,
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(1),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    static PURPLE5: CardDef = CardDef {
        number: "T-PP5",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    // The file's line was purple — the `_P2` face's value. Swap `Color::Blue` back to
    // `Color::Purple` in `digivolve` to fail.
    #[test]
    fn only_a_blue_lv5_may_digivolve_into_ryugumon() {
        let reg = Registry::new(vec![&CARD, &BLUE5, &PURPLE5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-B5"]));
        g.players[0].battle.push(inst(2, &["T-PP5"]));
        g.players[0].hand = vec!["BT19-027".into()];
        g.players[0].deck = vec!["T-B5".into()]; // §8-1-3 bonus draw source
        let legal = legal_actions(&g, &reg).expect("board query settles");
        assert!(
            legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            "the printed blue Lv.5 line is a legal source"
        );
        assert!(
            !legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            }),
            "a purple Lv.5 is not — purple is the _P2 face's colour"
        );
    }

    #[test]
    fn aquatic_rule_trait_and_single_blue_line() {
        assert!(
            test_base_traits(&CARD).any(|t| t == "水棲型"),
            "(Rule) [Aquatic]"
        );
        assert_eq!(CARD.digivolve.len(), 1);
        assert_eq!(
            CARD.digivolve[0].colors,
            &[Color::Blue],
            "the printed digivolve source is blue, like the card — purple is the _P2 face's value"
        );
    }

    // ＜Decode＞: an effect (non-battle) leave lets Ryugumon play a Lv.5 blue Digimon from its own
    // digivolution cards for free.
    #[test]
    fn decode_plays_blue_lv5_from_own_digivolution() {
        let reg = Registry::new(vec![&CARD, &BLUE5, &OPP_DEL]);
        let mut g = Game::new();
        g.turn = 1; // opponent deletes p0's Ryugumon by effect (battle = false)
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 50;
        // Ryugumon (iid 1) with a Lv.5 blue under-card.
        g.players[0].battle.push(inst(1, &["T-B5", "BT19-027"]));
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Ryugumon still left (no prevent)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-B5".to_string()]),
            "the Lv.5 blue under-card was played to the field for free"
        );
    }

    static SRC5_BLUE: CardDef = CardDef {
        number: "T-U5",
        name: "Blue5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    // effect[1] [When Digivolving]: play a ≤Lv4 blue Digimon from Ryugumon's own digivolution cards
    // free, driven by a real digivolve onto a stack already carrying a blue Lv.3 under-card.
    #[test]
    fn when_digivolving_plays_blue_le4_from_own_digivolution() {
        let reg = Registry::new(vec![&CARD, &SRC5_BLUE, &BLUE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 12;
        g.next_iid = 50;
        // The blue Lv.5 source, already carrying a blue Lv.3 under it.
        g.players[0].battle.push(inst(1, &["T-B3", "T-U5"]));
        g.players[0].hand = vec!["BT19-027".into()];
        g.players[0].deck = vec!["T-B3".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-B3".to_string()]),
            "the blue Lv.3 under-card was played to the field for free via [When Digivolving]"
        );
    }

    // [End of Your Turn]: return Ryugumon ITSELF (Lv.6, Q3083) → return an opponent's Lv.6 Digimon.
    #[test]
    fn eoyt_returns_self_and_opp_of_equal_level() {
        let reg = Registry::new(vec![&CARD, &OPP6, &BLUE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT19-027"])); // Ryugumon (self, Lv.6)
        g.players[1].battle.push(inst(10, &["T-O6"])); // opp Lv.6
        g.players[1].deck = vec!["T-B3".into()]; // a filler so p1's turn-start draw doesn't take the returned card
        let mut e = Engine::new(g, &reg);
        // End p0's turn → [End of Your Turn] fires for p0 (then the turn hands to p1, who draws).
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { ref options, .. } => {
                    let pick = *options.first().unwrap_or(&1);
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Ryugumon returned itself (cost)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opp Lv.6 was returned"
        );
        // Ryugumon went to the bottom of p0's deck (p0 does not draw — its turn just ended).
        assert!(
            c.players[0].deck.iter().any(|x| x == "BT19-027"),
            "Ryugumon to own deck bottom"
        );
        // The opp Lv.6 went to the bottom of p1's deck (p1 drew the filler from the top instead).
        assert!(
            c.players[1].deck.iter().any(|x| x == "T-O6"),
            "opp Digimon to its deck bottom"
        );
    }

    static OPP7: CardDef = CardDef {
        number: "T-O7",
        name: "Opp7mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };

    // §15-7-5: every opponent Digimon being ABOVE the level of anything you could return is the
    // benefit being empty — the cost's gate is still offered, the chosen Digimon really goes to the
    // deck bottom, and no "processing condition unmet" is reported.
    #[test]
    fn the_eoyt_gate_is_offered_with_no_low_enough_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP7, &BLUE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT19-027"])); // Ryugumon (Lv.6) — the only cost candidate
        g.players[1].battle.push(inst(10, &["T-O7"])); // opp Lv.7 > 6 → nothing to return
        g.players[1].deck = vec!["T-B3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&EOYT_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&EOYT_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { ref options, .. } => {
                    let pick = *options.first().unwrap_or(&1);
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_gate, "the EoYT gate was still offered");
        let c = e.committed();
        assert!(
            c.players[0].deck.iter().any(|x| x == "BT19-027"),
            "the cost was really paid (Ryugumon to its own deck bottom)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.7 opponent was never a target"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }
}
