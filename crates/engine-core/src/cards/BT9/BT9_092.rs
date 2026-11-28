//! BT9-092 Cool Boy（クールボーイ） — White Tamer, play cost 2.
//! Effect: [On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with [X Antibody] in its
//!           traits and 1 Option card with [X Antibody] in its traits among them to your hand. Place
//!           the rest at the bottom of your deck in any order.
//!         [Your Turn] When one of your Digimon digivolves into a same-level Digimon with [X Antibody]
//!           in its traits, you may suspend this Tamer to ＜Draw 1＞ and gain 1 memory.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//! Text override (Rule Changes ②, `docs/official-card-text-overrides.md`): the PRINT reads "gain 1
//! memory and ＜Draw 1＞"; official reordered the clause to fix the processing order (§15-1-2: a
//! single effect resolves in the ORDER WRITTEN, so the printed order IS the resolution order, not
//! typography), so the Effect above quotes the CURRENT text — `storage/cards.jsonl` still holds
//! the old print.
//!
//! Whole-card ownership: three boxes.
//!
//! - effect[0] `[On Play]` (BT9-008 two-distinct reveal idiom): reveal top 3, add up to TWO DISTINCT
//!   cards — group A = a Digimon card with the [X-Antibody] trait, group B = an Option card with the
//!   [X-Antibody] trait (Q1894 add whichever group has a candidate; Q1895 if both present you MUST add
//!   both). The B pick EXCLUDES the offset taken as A (the groups are disjoint by card type anyway,
//!   but fail-closed). The rest go to the deck bottom (one owned reveal batch).
//!
//! References: §15-7.

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt9_092::GROUP_X_ANTIBODY_DIGIMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt9_092::GROUP_X_ANTIBODY_OPTION;

use crate::decision::prompt::catalog::bt9_092::DIGI_PICK;
use crate::decision::prompt::catalog::bt9_092::OPTION_PICK;
use crate::decision::prompt::catalog::bt9_092::SUSPEND_GATE;

fn x_antibody(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt9_092::TRAIT_EXACT_1.matches(&d)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let offsets_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            // ONE window: the [X-Antibody] Digimon add and the [X-Antibody] Option add are
            // roles over the same reveal — "two distinct cards" is the window's unconditional cross-role
            // exclusion (the roles are disjoint by card type anyway, but fail-closed).
            let digi_offsets =
                offsets_where(&|d| d.card_type() == CardType::Digimon && x_antibody(d));
            let opt_offsets = offsets_where(&|d| d.is_option_card() && x_antibody(d));
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: DIGI_PICK.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_X_ANTIBODY_DIGIMON.clone()),
                            eligible: digi_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: OPTION_PICK.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_X_ANTIBODY_OPTION.clone()),
                            eligible: opt_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            let mut to_hand_offsets: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
            to_hand_offsets.extend(sets.get(1).cloned().unwrap_or_default());
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

const WHEN_YOU_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Event::Digivolved { iid: dv, .. } = ctx.event.clone() else {
            return false;
        };
        // "one of YOUR Digimon": the digivolving instance must be the controller's.
        let Some((p, _)) = crate::find_instance(ctx.game, &dv) else {
            return false;
        };
        if p != ctx.controller {
            return false;
        }
        let Some(inst) = ctx.game.instance(&dv) else {
            return false;
        };
        // The new top's PRINTED level (§8-1: the digivolve compares the cards' printed levels) + the
        // level of the card directly under it (the source it digivolved FROM = the last dv card).
        let new_level = top_card_def(ctx.game, ctx.registry, &dv)
            .map_or(CardNumber::ABSENT, |d| d.printed_level());
        if !new_level.exists() {
            return false;
        }
        let src_level = inst
            .digivolution_len()
            .checked_sub(1)
            .and_then(|i| inst.under(ctx.registry, i))
            .map_or(CardNumber::ABSENT, |d| d.printed_level());
        if !src_level.exists() {
            return false;
        }
        // "same-level Digimon with [X Antibody] in its traits": new top is X-Antibody AND new_level == src_level.
        let new_top_x = top_card_def(ctx.game, ctx.registry, dv).is_some_and(|d| x_antibody(&d));
        if !new_top_x || new_level != src_level {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7 cost = suspend THIS Tamer: unavailable if already suspended / locked.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![
                Op::Draw {
                    player: ctx.controller,
                    n: 1,
                },
                Op::GainMemory {
                    player: ctx.controller,
                    delta: 1,
                },
            ]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT9-092",
    name: "クールボーイ",
    card_type: CardType::Tamer,
    colors: &[Color::White],
    play_cost: CardNumber::new(2),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying its memory cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with [X Antibody] in its traits and 1 Option card with [X Antibody] in its traits among them to your hand. Place the rest at the bottom of your deck in any order.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「X抗体」を持つデジモンカードと特徴に「X抗体」を持つオプションカード1枚ずつを手札に加える。残りは好きな順番でデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中擁有「X抗體」特徵的數碼寶貝卡和擁有「X抗體」特徵的行動卡各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“X抗体”特征的数码宝贝卡牌和1张拥有“X抗体”特征的选项卡牌加入手牌。剩余的卡牌可自选顺序放回卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When one of your Digimon digivolves into a same-level Digimon with [X Antibody] in its traits, you may suspend this Tamer to gain 1 memory and ＜Draw 1＞.",
                "【自分のターン】自分のデジモンが特徴に「X抗体」を持つ同じLv.のデジモンに進化したとき、このテイマーをレストさせることで、メモリー+1し、≪1ドロー≫。",
                "【我方回合】我方數碼寶貝進化成擁有「X抗體」特徵的相同Lv.數碼寶貝時，使此馴獸師休息，記憶體+1，《1抽》。",
                "【我方的回合】当我方数码宝贝进化成拥有“X抗体”特征且相同Lv.的数码宝贝时，可将此驯兽师转换为休息状态，并使内存值+1，且《抽1张卡》。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::staged(
            When::WhenYouDigivolve,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_YOU_DIGIVOLVE_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static XAB_DIGI: CardDef = CardDef {
        number: "T-XD",
        name: "Xdigimon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    static XAB_OPT: CardDef = CardDef {
        number: "T-XO",
        name: "Xoption",
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.4 base.
    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A SAME-LEVEL (Lv.4) X-Antibody Digimon with a "0 from [Basemon]" line (keeps the same level).
    static SAME_LEVEL_X: CardDef = CardDef {
        number: "T-SLX",
        name: "Slxmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        digivolve: &[DigivolveReq {
            name_exact: Some("Basemon"),
            cost: 0,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A HIGHER-level (Lv.5) X-Antibody Digimon with a normal line from Lv.4 (NOT same-level).
    static HIGHER_X: CardDef = CardDef {
        number: "T-HX",
        name: "Hxmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        digivolve: &[DigivolveReq {
            colors: &[Color::White],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [On Play]: reveal 3 = X-Digimon, X-Option, filler → add BOTH (Q1895), filler to deck bottom.
    #[test]
    fn on_play_adds_both_distinct() {
        let reg = Registry::new(vec![&CARD, &XAB_DIGI, &XAB_OPT, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT9-092".into()];
        // tail = top: revealed top 3 = XAB_DIGI(o0), XAB_OPT(o1), FILLER(o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-XO".into(), "T-XD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-XD".to_string()),
            "X-Antibody Digimon added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-XO".to_string()),
            "X-Antibody Option added"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "filler not added"
        );
    }

    // [Your Turn]: digivolving into a SAME-LEVEL X-Antibody Digimon → suspend the Tamer, +1 memory + draw.
    #[test]
    fn same_level_x_digivolve_suspends_tamer_for_memory_and_draw() {
        let reg = Registry::new(vec![&CARD, &BASE, &SAME_LEVEL_X]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(on_field(1, "BT9-092")); // Tamer
        g.players[0].battle.push(on_field(2, "T-BASE")); // Lv.4 source
        g.players[0].hand = vec!["T-SLX".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let before_hand = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        while r == StepResult::AwaitDecision {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            r = e.answer_choice(Answer::Bool(true)); // suspend
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Tamer suspended"
        );
        // hand: started [T-SLX] (1). Digivolve T-SLX away (0), §8-1-3 digivolve draw (+1 → 1), then the
        // effect's ＜Draw 1＞ (+1 → 2). Net = before_hand + 1.
        assert_eq!(
            c.players[0].hand.len(),
            before_hand + 1,
            "§8-1-3 draw + the effect's ＜Draw 1＞"
        );
        // Rule Changes ② reordered the printed clause to "＜Draw 1＞ and gain N memory"
        // to fix the processing order. §15-1-2 ("a single effect resolves in the ORDER WRITTEN")
        // is why that is a rules change and not typography; the event stream is the one surface
        // that shows the order today, so that is where it is asserted.
        assert_eq!(
            common::draw_memory_order(&e),
            ["draw", "memory"],
            "＜Draw 1＞ resolves before the memory gain"
        );
    }

    // [Your Turn]: digivolving into a HIGHER-level X-Antibody Digimon does NOT open the window.
    #[test]
    fn higher_level_x_digivolve_does_not_offer() {
        let reg = Registry::new(vec![&CARD, &BASE, &HIGHER_X]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(on_field(1, "BT9-092"));
        g.players[0].battle.push(on_field(2, "T-BASE"));
        g.players[0].hand = vec!["T-HX".into()];
        let mut e = Engine::new(g, &reg);
        let mut gates = 0;
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        while r == StepResult::AwaitDecision {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                gates += 1;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            gates, 0,
            "a higher-level digivolve target does not open the window"
        );
    }

    // [Security]: play this Tamer for free off a security check.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(on_field(1, "T-FILL"));
        g.players[0].security = vec!["BT9-092".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT9-092")),
            "Cool Boy was played from security for free"
        );
    }
}
