//! BT24-026 Hyogamon（ヒョーガモン） — Digimon / Blue·Purple / Lv.4 / DP 4000 / play 4 / Champion / Virus /
//!   [Ice-Snow]/[Titan]/[TS].
//! Digivolve: Blue·Purple Lv.3: Cost 3 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[Demon]/[TS] trait: Cost 2 (trait "/" OR =
//!   two lines).
//! [Effect]
//!   When this card is trashed from the hand, if you have 5 or fewer cards in your hand, ＜Draw 1＞.
//!   [On Play] [When Attacking] [Once Per Turn] By trashing 1 card in your hand, 1 of your Digimon
//!     with the [Demon], [Shaman] or [Titan] trait gains ＜Jamming＞ and ＜Blocker＞ until your
//!     opponent's turn ends.
//!   (Rule) Trait: Has [Demon] Type.
//! [Inherited]
//!   [Your Turn] [Once Per Turn] When your hand is trashed from, this [Demon] or [Titan] trait
//!     Digimon may digivolve into [Titamon] or a [Titan] trait Digimon card in the trash with the
//!     digivolution cost reduced by 1.
//! [Security] (none)
//!
//! References: Q5606, Q5607, §15-14-1, §15-7.

use crate::cards::card_bt24_009::titan_hand_trashed_digivolve;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_026::GRANT_GATE;
use crate::decision::prompt::catalog::bt24_026::GRANT_PICK;
use crate::decision::prompt::catalog::bt24_026::TRASH_PICK;

/// Box 1 (self-in-trash reactor): when this card is trashed from your hand, if your hand is 5 or
/// fewer (live at activation, Q5607), ＜Draw 1＞.
fn self_trashed_draw(ctx: &Ctx) -> RunResult {
    let Event::HandTrashedByEffect { player, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if player != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let hand_le5 = ctx.game.hand_len(ctx.controller) <= 5;
    if !hand_le5 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

/// Own [Demon]/[Shaman]/[Titan] Digimon — an OR-of-traits the AND-only `Filter` can't express, so
/// the candidate list is built by hand off `all_digimons(your_digimon)` + an `base_traits`
/// check (the BT23-025 `pick_from_iids` idiom).
fn own_demon_shaman_titan_targets(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| {
                crate::card_query::catalog::bt24_026::TRAIT_EXACT_1.matches(&d)
                    || crate::card_query::catalog::bt24_026::TRAIT_EXACT_2.matches(&d)
                    || crate::card_query::catalog::bt24_026::TRAIT_EXACT_3.matches(&d)
            })
        })
        .collect()
}

/// Box 2 (M5 `[On Play]/[When Attacking][OPT]`): by trashing 1 hand card, grant 1 own
/// [Demon]/[Shaman]/[Titan] Digimon ＜Jamming＞ + ＜Blocker＞ until the opponent's turn ends.
const TRASH_TO_GRANT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let has_hand = !ctx.game.own_hand().is_empty();
        if !has_hand {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&GRANT_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-7-2 / §15-8-3-7: the pool is read, and chosen from, on the post-cost board.
            let mut ops: Vec<Op> = Vec::new();
            let targets = own_demon_shaman_titan_targets(ctx);
            if !targets.is_empty()
                && let Some(t) = ctx
                    .pick_from_iids_prompt(targets, 1, 1, &GRANT_PICK)?
                    .first()
                    .cloned()
            {
                let dur = until_their_turn_end(ctx);
                ops.push(Op::GrantKeyword {
                    targets: vec![t.clone()],
                    keyword: Kw::Jamming,
                    duration: dur.clone(),
                });
                ops.push(Op::GrantKeyword {
                    targets: vec![t],
                    keyword: Kw::Blocker,
                    duration: dur,
                });
            }
            Ok(ops_or_nothing(ops))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT24-026",
    name: "ヒョーガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Demon]/[TS] trait: trait OR = two lines.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["鬼人型"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::ICE_SNOW,
        crate::TypeTrait::TITAN,
        crate::TypeTrait::TS,
    ],
    // (Rule) Trait: Has [Demon] Type.
    rule_traits: &["鬼人型"],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Attacking] [Once Per Turn]",
                "【登場時】【アタック時】[ターンに1回]",
                "【登場時】【攻擊時】［每回合1次］",
                "【登场时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Attacking] [Once Per Turn] By trashing 1 card in your hand, 1 of your Digimon with the [Demon], [Shaman] or [Titan] trait gains ＜Jamming＞ and ＜Blocker＞ until your opponent's turn ends.",
                "【登場時】【アタック時】[ターンに1回]自分の手札1枚を破棄することで、相手のターン終了まで、特徴に「鬼人型」/「神人型」/「タイタン族」を持つ自分のデジモン1体は≪ジャミング≫と≪ブロッカー≫を得る。",
                "【登場時】【攻擊時】［每回合1次］廢除我方手牌1張，在對方回合結束前，我方1隻擁有「鬼人型」/「神人型」/「泰坦族」特徵的數碼寶貝獲得《干擾》和《格擋》。",
                "【登场时】【攻击时】[每回合1次]可丢弃我方的1张手牌，直到对方的回合结束为止，我方1只拥有“鬼人型”/“神人型”/“泰坦族”特征的数码宝贝获得《干扰》和《阻挡者》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When your hand is trashed from, this [Demon] or [Titan] trait Digimon may digivolve into [Titamon] or a [Titan] trait Digimon card in the trash with the digivolution cost reduced by 1.",
                "【自分のターン】[ターンに1回]自分の手札が破棄されたとき、特徴に「鬼人型」/「タイタン族」を持つこのデジモンをトラッシュの「タイタモン」か特徴に「タイタン族」を持つデジモンカードに支払う進化コスト-1で進化できる。",
                "【我方回合】［每回合1次］我方手牌被廢除時，擁有「鬼人型」/「泰坦族」特徵的此數碼寶貝可以耗費進化消耗值-1進化成廢卡區的「泰坦獸」或擁有「泰坦族」特徵的數碼寶貝卡。",
                "【我方的回合】[每回合1次]当我方的手牌被丢弃时，可以将拥有“鬼人型”/“泰坦族”特征的此数码宝贝以需支付的进化费用-1进化成废弃区中的“泰坦兽”或拥有“泰坦族”特征的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card is trashed from the hand, if you have 5 or fewer cards in your hand, ＜Draw 1＞.",
                "このカードが手札から破棄されたとき、自分の手札が5枚以下なら、≪1ドロー≫。",
                "這張卡片從手牌中被廢除時，若我方手牌在5張卡片以下，《1抽》。",
                "当此卡牌从手牌中被丢弃时，若我方持有的手牌不多于5张，则《抽1张卡》。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::TrashedByEffect,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| self_trashed_draw(ctx),
            },
        ),
        // [On Play][When Attacking][Once Per Turn] — the M5 combined box (single OPT key).
        Effect::staged(
            When::WhenPlayedOrAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &TRASH_TO_GRANT_STAGES,
            },
        ),
        Effect::new(
            When::HandTrashedByEffect,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| titan_hand_trashed_digivolve(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Demon]-trait own Digimon (the box-2 grant target).
    static DEMON_DGM: CardDef = CardDef {
        number: "T-DEMON",
        name: "Demonmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DEMON],
        ..CardDef::EMPTY
    };
    // A traitless own Digimon (never a valid grant target).
    static PLAIN_DGM: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A [Titan] Lv.5 target for the inherited trash-digivolve; accepts a blue Lv.4 host for cost 3
    // (BT24-009 idiom — the inherited box shares `titan_hand_trashed_digivolve` verbatim).
    static TITAN5: CardDef = CardDef {
        number: "T-TITAN5",
        name: "Titan5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::TITAN],
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    fn trash_one(ctx: &Ctx) -> RunResult {
        let p = ctx.controller;
        let indices = ctx.pick_cards(p, CardZone::Hand, 1, 1)?;
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::TrashFromHand { player: p, indices },
        ]))
    }
    static TRASHER: CardDef = CardDef {
        number: "T-TRASH",
        name: "Trasher",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| trash_one(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines_and_rule_trait() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour = OR lines"
        );
        assert_eq!(CARD.digivolve.len(), 4, "2 colour lines + 2 trait OR lines");
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["鬼人型"] && r.level == Some(3) && r.cost == 2)
        );
        // (Rule) Has [Demon] Type — feeds base_traits (satisfies the inherited host gate).
        assert!(
            test_base_traits(&CARD).any(|t| t == "鬼人型"),
            "rule trait [Demon] present"
        );
    }

    // Box 1: an own effect trashes Hyogamon from the hand with ≤5 left → ＜Draw 1＞.
    #[test]
    fn trashed_from_hand_with_small_hand_draws() {
        let reg = Registry::new(vec![&CARD, &TRASHER, &FILLER, &DEMON_DGM]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].hand = vec!["T-TRASH".into(), "BT24-026".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        // §4-22: the Blue option needs a blue field Digimon/Tamer to be usable.
        g.players[0].battle.push(inst(30, &["T-DEMON"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(c.players[0].trash.iter().any(|t| t == "BT24-026"));
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "1 left after the trash + 1 drawn (hand ≤5)"
        );
    }

    // Box 2 [On Play]: pay 1 hand card → an own [Demon] Digimon gains ＜Jamming＞ + ＜Blocker＞.
    #[test]
    fn on_play_trash_grants_jamming_blocker() {
        let reg = Registry::new(vec![&CARD, &DEMON_DGM, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT24-026".into(), "T-FILL".into()];
        g.players[0].battle.push(inst(5, &["T-DEMON"])); // the grant target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![5])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(c.players[0].hand.is_empty(), "the cost card was trashed");
        assert!(
            crate::has_keyword(c, &reg, 5, Property::Jamming),
            "granted ＜Jamming＞"
        );
        assert!(
            crate::has_keyword(c, &reg, 5, Property::Blocker),
            "granted ＜Blocker＞"
        );
    }

    // Box 2 self-target: On Play, Hyogamon itself carries the (Rule) [Demon] trait, so it is always
    // a valid grant target for its own box even when the only other field-mate is traitless — the
    // gate fires and it can grant ＜Jamming＞/＜Blocker＞ to itself.
    #[test]
    fn on_play_self_is_valid_demon_target() {
        let reg = Registry::new(vec![&CARD, &PLAIN_DGM, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT24-026".into(), "T-FILL".into()];
        g.players[0].battle.push(inst(5, &["T-PLAIN"])); // traitless — Hyogamon itself is the target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // Target the just-played Hyogamon (iid 40, the first free iid).
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![40])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(c.players[0].hand.is_empty(), "the cost card was trashed");
        assert!(
            crate::has_keyword(c, &reg, 40, Property::Jamming),
            "Hyogamon granted itself ＜Jamming＞"
        );
        assert!(
            crate::has_keyword(c, &reg, 40, Property::Blocker),
            "Hyogamon granted itself ＜Blocker＞"
        );
        assert!(
            !crate::has_keyword(c, &reg, 5, Property::Jamming),
            "the traitless mate got nothing"
        );
    }

    // Box coverage: the inherited M3 box (effect[2], shared verbatim with BT24-009) —
    // an own effect trashes a hand card → the [Demon]-trait host may digivolve into the trash
    // [Titan] card at line cost 3 − 1 = 2.
    #[test]
    fn inherited_m3_hand_trash_digivolves_host_from_trash() {
        let reg = Registry::new(vec![&CARD, &DEMON_DGM, &TITAN5, &TRASHER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 40;
        // Host: Demonmon (a [Demon] Digimon) with Hyogamon as its digivolution card.
        g.players[0].battle.push(inst(1, &["BT24-026", "T-DEMON"]));
        g.players[0].hand = vec!["T-TRASH".into(), "T-FILL".into()];
        g.players[0].trash = vec!["T-TITAN5".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // the §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-TITAN5"),
            "the host digivolved into the trash [Titan] card"
        );
        assert_eq!(
            c.memory,
            6 - 2,
            "line cost 3 reduced by 1 → 2 paid (M3 discount)"
        );
        assert!(
            !c.players[0].trash.iter().any(|t| t == "T-TITAN5"),
            "the target left the trash"
        );
    }
}
