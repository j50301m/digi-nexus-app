//! BT22-072 Lekismon（レキスモン） — Digimon / Purple·Blue / Lv.4 / DP 6000 / play 5 / Champion / Data /
//!   [Beastkin]/[Night Claw]/[CS].
//! Digivolve: Purple/Blue Lv.3: Cost 3 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.3 w/[Night Claw]/[Light Fang]/[CS] trait: Cost 2.
//! [Effect]
//!   [When Digivolving] If this Digimon's stack has 2 or more same-level cards, you may play 1 Tamer
//!     card with the [Night Claw] or [Light Fang] trait from your hand without paying the cost. This
//!     effect can't play cards with the same name as any of your Tamers.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When this Digimon with the [Night Claw], [Light Fang] or [Galaxy]
//!     trait would be deleted, by trashing 2 same-level cards from its digivolution cards, it isn't
//!     deleted.
//! [Security] (none)
//! Q&A: Q4930 — "2 or more same-level cards" = 2+ cards sharing a level among ALL stacked cards (the
//!   top included; e.g. a Lv.4 with a Lv.4 digivolution card, or a Lv.5 with two Lv.4s).
//!
//! - digivolve: "Purple/Blue Lv.3 cost 3" = TWO single-colour OR lines (§4-24); the special condition
//!   "Lv.3 w/[Night Claw]/[Light Fang]/[CS]" is an OR-of-traits → THREE single-trait lines cost 2.
//!
//! - effect[0] `[When Digivolving]`: gated on ≥2 same-level cards in the stack → labeled yes/no gate →
//!   play 1 [Night Claw]/[Light Fang]-trait Tamer from hand for free, EXCLUDING any card whose name
//!   equals a field Tamer of yours ("can't play cards with the same name as any of your Tamers").
//!
//! References: Q1803.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_072::LEVEL_PICK;
use crate::decision::prompt::catalog::bt22_072::PAIR_PICK;
use crate::decision::prompt::catalog::bt22_072::PLAY_GATE;
use crate::decision::prompt::catalog::bt22_072::PLAY_PICK;
use crate::decision::prompt::catalog::bt22_072::PREVENT_GATE;

/// Whether `iid`'s stack has 2+ cards sharing a level among ALL stacked cards (top included, Q4930).
fn stack_has_two_same_level(ctx: &Ctx, iid: Iid) -> bool {
    stack_has_same_level_pair(ctx.game, ctx.registry, iid)
}

/// The controller's field Tamers — the cards "the same name as any of your Tamers" asks about.
fn your_tamers(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .map(|i| i.iid())
        .collect()
}

/// `[When Digivolving]`: ≥2 same-level → play 1 [Night Claw]/[Light Fang] Tamer from hand for free
/// (excluding same-named-as-a-field-Tamer cards).
fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !stack_has_two_same_level(ctx, me) {
        return Ok(Outcome::Nothing);
    }
    let p = ctx.controller;
    let banned = your_tamers(ctx);
    let cands: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Tamer
                    && (crate::card_query::catalog::bt22_072::TRAIT_EXACT_1.matches(&d)
                        || crate::card_query::catalog::bt22_072::TRAIT_EXACT_2.matches(&d))
                    && !banned
                        .iter()
                        .any(|t| ctx.game.shares_name_with_card(ctx.registry, t, d))
            })
        })
        .map(|(i, _)| i)
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&pos) = ctx
            .for_play(
                p,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&index) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone: Zone::Hand,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// Inherited `[All Turns][OPT]` survive-by-trashing: prevent this deletion by trashing 2 same-level
/// digivolution cards (any deletion cause; the carrier must have [Night Claw]/[Light Fang]/[Galaxy]).
static INHERITED_WOULD_BE_DELETED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldBeDeleted { iid, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(host) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != host {
            return false; // subject-keyed, but guard anyway
        }
        // "this Digimon with the [Night Claw], [Light Fang] or [Galaxy] trait" — the carrier's top traits.
        let trait_ok = top_card_def(ctx.game, ctx.registry, host).is_some_and(|d| {
            crate::card_query::catalog::bt22_072::TRAIT_EXACT_1.matches(&d)
                || crate::card_query::catalog::bt22_072::TRAIT_EXACT_2.matches(&d)
                || crate::card_query::catalog::bt22_072::TRAIT_EXACT_3.matches(&d)
        });
        if !trait_ok {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::TrashSameLevelPair {
            host: CostPlacementHost::This,
            level_prompt: &LEVEL_PICK,
            pair_prompt: &PAIR_PICK,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT22-072",
    name: "レキスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Blue],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Night Claw]/[Light Fang]/[CS]: Cost 2 (OR = 3 lines).
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["ナイトクロウ"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["ライトファング"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BEASTKIN,
        crate::TypeTrait::NIGHT_CLAW,
        crate::TypeTrait::CS,
    ],
    effect_texts: &[
        EffectText {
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
                "[When Digivolving] If this Digimon's stack has 2 or more same-level cards, you may play 1 Tamer card with the [Night Claw] or [Light Fang] trait from your hand without paying the cost. This effect can't play cards with the same name as any of your Tamers.",
                "【進化時】このデジモンにLv.の同じカードが2枚以上重ねられているなら、自分の手札から、特徴に「ナイトクロウ」/「ライトファング」を持つテイマーカード1枚をコストを支払わずに登場できる。この効果では、自分のテイマーと同じ名称のカードは登場できない。",
                "【進化時】若疊放在此數碼寶貝、相同Lv.的卡片有2張以上，從我方手牌中，1張擁有「夜之鴉」/「光之牙」特徵的馴獸師卡不需耗費消耗值即可登場。以此效果，和我方馴獸師相同名稱的卡片無法登場。",
                "【进化时】若此数码宝贝中重叠有2张或更多Lv.数值相同的卡牌，则可以从我方的手牌中，不支付费用登场1张拥有“夜之爪”/“光之牙”特征的驯兽师卡牌。通过此效果，无法登场与我方场上的驯兽师名称相同的卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon with the [Night Claw], [Light Fang] or [Galaxy] trait would be deleted, by trashing 2 same-level cards from its digivolution cards, it isn't deleted.",
                "【お互いのターン】[ターンに1回]特徴に「ナイトクロウ」/「ライトファング」/「銀河型」を持つこのデジモンが消滅するとき、このデジモンの進化元から、Lv.の同じカード2枚を破棄することで、消滅しない。",
                "【雙方回合】［每回合1次］擁有「夜之鴉」/「光之牙」/「銀河型」特徵的此數碼寶貝即將消滅時，從此數碼寶貝的進化元中，廢除2張相同Lv.的卡片，即不會消滅。",
                "【双方的回合】[每回合1次]当拥有“夜之爪”/“光之牙”/“银河型”特征的此数码宝贝将要被消灭时，可从此数码宝贝的进化源中，丢弃2张Lv.数值相同的卡牌，并使此数码宝贝不会被消灭。",
            ),
        },
    ],
    effects: &[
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
            When::WouldBeDeleted,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_WOULD_BE_DELETED_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static NC_TAMER: CardDef = CardDef {
        number: "T-NCT",
        name: "NightTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::NIGHT_CLAW],
        ..CardDef::EMPTY
    };
    static NC4: CardDef = CardDef {
        number: "T-NC4",
        name: "NC4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::NIGHT_CLAW],
        ..CardDef::EMPTY
    };
    static NC3: CardDef = CardDef {
        number: "T-NC3",
        name: "NC3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::NIGHT_CLAW],
        ..CardDef::EMPTY
    };
    // A Purple Option that deletes 1 opponent Digimon (an effect-driven deletion for the prevent).
    fn del(ctx: &Ctx) -> RunResult {
        let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
            iid: ctx.game.test_reference(t),
        }]))
    }
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deleter",
        card_type: CardType::Option,
        colors: &[Color::Blue], // matches p1's Blue source for §4-22
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| del(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] (effect index 0): digivolving from a stack with 2 same-level (Lv.3)
    // cards plays a [Night Claw] Tamer from hand for free.
    #[test]
    fn when_digivolving_with_two_same_level_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &NC3, &NC_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 40;
        // Source stack has 2 Lv.3 cards already — the condition reads the WHOLE post-digivolve stack.
        g.players[0].battle.push(inst(1, &["T-NC3", "T-NC3"]));
        g.players[0].hand = vec!["BT22-072".into(), "T-NCT".into()];
        g.players[0].deck = vec!["T-NC3".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            // T-NC3's top matches BOTH the Blue Lv.3 line (cost 3) and the [Night Claw] special
            // line (cost 2) — a §8-1-2-1 cost-mode choice comes first; take the cheaper line.
            &[
                Answer::Number(0),
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))),
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-NCT")),
            "the [Night Claw] Tamer was played from hand for free"
        );
    }

    // Inherited: with 2 same-level (Lv.3) digivolution cards, an effect deletion is prevented.
    #[test]
    fn survive_by_trashing_two_same_level() {
        let reg = Registry::new(vec![&CARD, &NC4, &NC3, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1's Option is an opponent effect to p0
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3; // memory on p1's side
        g.next_iid = 40;
        // p0's stack: [NC3, NC3, BT22-072, NC4(top)] — two Lv.3 under-cards, carrier has [Night Claw].
        g.players[0]
            .battle
            .push(inst(1, &["T-NC3", "T-NC3", "BT22-072", "T-NC4"]));
        g.players[1].battle.push(inst(20, &["T-NC3"])); // a Blue colour source (§4-22) for the Option
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the deletion was prevented"
        );
    }

    // §15-7-2 / Q2006 + Q2002: the controller also has a BT10-084 Tactimon with NO
    // digivolution cards. On the opponent's turn it may take the trash instead, and a redirect onto a
    // bare stack "still resolves, trashing nothing" (Q2002) — so none of the cards the cost asked for
    // are removed, the "by trashing" condition is unmet, and the leave happens after all.
    #[test]
    fn a_tactimon_redirect_onto_a_bare_stack_leaves_the_cost_unmet() {
        let reg = Registry::new(vec![
            &CARD,
            &NC4,
            &NC3,
            &DELETER,
            &crate::cards::card_bt10_084::CARD,
        ]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["T-NC3", "T-NC3", "BT22-072", "T-NC4"]));
        g.players[0].battle.push(inst(2, &["BT10-084"])); // bare Tactimon
        g.players[1].battle.push(inst(20, &["T-NC3"]));
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseReaction { .. } => e.answer_choice(Answer::Number(0)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(guard < 25, "the decision loop terminated");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "§15-7-2: the redirect trashed 0 of 2 ⇒ the cost is unmet ⇒ the deletion happened"
        );
    }
}
