//! BT20-097 The Apostle of Doom Descends!（破滅の使徒降臨！！） — Option / Purple·Black / play cost 3 /
//!   [X Antibody]·[X Program].
//! [Effect]
//!   [Main] 1 of your Digimon may digivolve into a level 6 or lower Digimon card with [Dex] or [DeathX]
//!     in its name in the trash with the digivolution cost reduced by 4. Then, place this card in the
//!     battle area.
//!   [All Turns] When any of your [DexDorugoramon] would leave the battle area, ＜Delay＞.
//!   ・By returning 1 [Dorumon] from those Digimon's digivolution cards to the hand, you may play 1
//!     [DeathXmon] from your trash without paying the cost.
//! [Inherited] (none)
//! [Security] [Security] You may play 1 [Dorumon] from your hand or trash without paying the cost.
//!   Then, add this card to the hand.
//!
//! References: §16-17.

use crate::card_query::catalog::bt20_097 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_097::DEATHXMON_PICK;

use crate::decision::prompt::catalog::bt20_097::SECURITY_GATE;

use crate::decision::prompt::catalog::bt20_097::DORUMON_COST_PICK;

use crate::decision::prompt::catalog::bt20_097::DELAY_GATE;
use crate::decision::prompt::catalog::bt20_097::MAIN_SOURCE_PICK;
use crate::decision::prompt::catalog::bt20_097::MAIN_TRASH_PICK;
/// Whether a card's name contains [Dex] or [DeathX] (§2-3-1-3 contains, alias-aware).
fn dex_or_deathx(def: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&def)
}

/// A ≤Lv.6 Digimon card with [Dex]/[DeathX] in its name — the [Main] digivolve target predicate.
fn dex_deathx_le6_digimon(def: LiveCard<'_>) -> bool {
    def.printed_card_type() == CardType::Digimon
        && dex_or_deathx(def)
        && def.printed_level().matches(|l| l <= 6)
}

/// A Digimon card named exactly [Dorumon] (the security free-play predicate).
fn dorumon(def: LiveCard<'_>) -> bool {
    def.printed_card_type() == CardType::Digimon && query::PRINTED_2.matches(&def)
}

/// The trash slots `source` may digivolve into — the engine's own enumeration, restricted to
/// "a level 6 or lower Digimon card with [Dex] or [DeathX] in its name".
fn eligible_slots(ctx: &Ctx, source: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &source,
        CardZone::Trash,
        &crate::effect_evolution::catalog::bt20_097::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &dex_deathx_le6_digimon,
    )
}

/// `[Main]`: optionally digivolve one of your Digimon into a ≤Lv.6 [Dex]/[DeathX] card in the trash
/// (cost -4, requirements NOT waived); then place this card in the battle area.
fn main_digivolve_then_place(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let sources: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|src| !eligible_slots(ctx, src.clone()).is_empty())
        .collect();
    if !sources.is_empty()
        && let Some(source) = ctx
            .pick_from_iids_prompt(sources, 0, 1, &MAIN_SOURCE_PICK)?
            .first()
            .cloned()
    {
        let cands = eligible_slots(ctx, source.clone());
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&ti| ctx.game.trash(p).get(ti).cloned())
            .collect();
        if let Some(&j) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &MAIN_TRASH_PICK)?
            .first()
            && let Some(&trash_index) = cands.get(j)
        {
            return Ok(Outcome::Sequence(vec![
                Op::EffectDigivolveFromTrash {
                    controller: ctx.controller,
                    target: source,
                    trash_index,
                    payment: Payment::PrintedCost { discount: 4 },
                    requirements: crate::effect_evolution::catalog::bt20_097::RESPECT.mode(),
                    lines: LineScope::PrintedRequirements,
                    line_cost_cap: None,
                },
                Op::PlaceThisOptionInBattle,
            ]));
        }
    }
    // No digivolve (declined / no pair) — still place this card in the battle area.
    Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle]))
}

/// `[All Turns]` ＜Delay＞ board observer: when another of your [DexDorugoramon] would leave, optionally
/// trash this placed Option to return a [Dorumon] from that Digimon's dvc and play a [DeathXmon] free.
use crate::decision::prompt::catalog::bt20_097::HOST_PICK;

fn leaving_dexdorugoramon(ctx: &Ctx) -> Vec<Iid> {
    let Event::WouldLeaveBoard { members } = &ctx.event else {
        return vec![];
    };
    members
        .iter()
        .filter(|m| {
            m.facts.as_ref().is_some_and(|d| {
                d.owner == ctx.controller && d.is_digimon && d.matches_name(&query::NAME_EXACT_1)
            })
        })
        .map(|m| m.iid.clone())
        .collect()
}
static DELAY_LEAVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        !leaving_dexdorugoramon(ctx).is_empty()
            && ctx.self_iid.clone().is_some_and(|iid| {
                ctx.game
                    .instance(&iid)
                    .is_some_and(|inst| inst.entered_turn() != ctx.game.turn_count())
            })
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::By(CostClause {
            clause: CostClauseId::By(0),
            offer: CostOffer::Required,
            payment: CostPlan::One(CostPart::ReturnDigivolution {
                host: CostPlacementHost::OptionalField {
                    candidates: leaving_dexdorugoramon,
                    prompt: &HOST_PICK,
                },
                accept: dorumon,
                prompt: &DORUMON_COST_PICK,
                to_deck_bottom: false,
            }),
            benefit: &EffectStage::Process(|ctx, _| {
                let Some(&index) = ctx
                    .for_play(
                        ctx.controller,
                        CardZone::Trash,
                        ctx.pick_zone_cards_prompt(
                            ctx.controller,
                            CardZone::Trash,
                            CardFilter::any()
                                .card_type(CardType::Digimon)
                                .matches_name(&query::NAME_EXACT_2),
                            0,
                            1,
                            &DEATHXMON_PICK,
                        ),
                    )?
                    .first()
                else {
                    return Ok(Outcome::Nothing);
                };
                Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                    player: ctx.controller,
                    zone: Zone::Trash,
                    index,
                    payment: Payment::WithoutPaying,
                    trigger_on_play: true,
                    then_grant: None,
                    enters_suspended: false,
                }]))
            }),
        }),
    }),
};

/// `[Security]`: optionally play 1 [Dorumon] from hand/trash for free, then add this card to the hand.
fn security_play_dorumon_then_add(ctx: &ActivationCtx) -> RunResult {
    let mut ops = match play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        dorumon,
        &SECURITY_GATE,
    )? {
        Outcome::Sequence(ops) => ops,
        _ => Vec::new(),
    };
    // "Then, add this card to the hand" — the in-flight security Option goes to the hand instead of
    // the §13 default trash (`Op::ReturnThisSecurityCard`, ST3-13/14 idiom).
    ops.push(Op::ReturnThisSecurityCard);
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-097",
    name: "破滅の使徒降臨！！",
    card_type: CardType::Option,
    colors: &[Color::Purple, Color::Black],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::X_ANTIBODY, crate::TypeTrait::X_PROGRAM],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 [Dorumon] from your hand or trash without paying the cost. Then, add this card to the hand.",
                "【セキュリティ】自分の手札/トラッシュから、「ドルモン」1枚をコストを支払わずに登場できる。その後、このカードを手札に加える。",
                "【安全區】從我方手牌/廢卡區中，1張「多路獸」不需耗費消耗值即可登場。之後，將這張卡片加入手牌。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张“多路兽”。此后，此卡牌加入手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] 1 of your Digimon may digivolve into a level 6 or lower Digimon card with [Dex] or [DeathX] in its name in the trash with the digivolution cost reduced by 4. Then, place this card in the battle area.",
                "【メイン】自分のデジモン1体をトラッシュの名称に「デクス」を含むLv.6以下のデジモンカードに支払う進化コスト-4で進化できる。その後、このカードをバトルエリアに置く。",
                "【主要】我方1隻數碼寶貝可以耗費進化消耗值-4進化成廢卡區中名稱包含「死X(死亡)」Lv.6以下的數碼寶貝卡。之後，將這張卡片放置在戰鬥區。",
                "【主要】可以将我方1只数码宝贝以需支付的进化费用-4进化成废弃区中的名称中包含“死X”且等级不高于Lv.6的数码宝贝卡牌。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When any of your [DexDorugoramon] would leave the battle area, ＜Delay＞.・By returning 1 [Dorumon] from those Digimon's digivolution cards to the hand, you may play 1 [DeathXmon] from your trash without paying the cost.",
                "【お互いのターン】自分の「デクスドルゴラモン」がバトルエリアを離れるとき、≪ディレイ≫。・そのデジモンの進化元から、「ドルモン」1枚を手札に戻すことで、自分のトラッシュから、「デクスモン」1枚をコストを支払わずに登場できる。",
                "【雙方回合】我方的「死亡多路戰龍獸」即將離開戰鬥區時，《延遲》。・從該數碼寶貝的進化元中，將1張「多路獸」放回手牌，從我方廢卡區中，1張「死X獸」不需耗費消耗值即可登場。",
                "【双方的回合】当我方的“死X多路战龙兽”将要离开战斗区时，《延迟》。\n·可从该数码宝贝的进化源中，将1张“多路兽”放回到手牌中，并可以从我方的废弃区中，不支付费用登场1张“死X兽”。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_digivolve_then_place(ctx),
        }),
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_LEAVE_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play_dorumon_then_add(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A purple·black Lv.5 source the [Dex]/[DeathX] Lv.6 trash card digivolves from. Dual-coloured so a
    // single field card satisfies BT20-097's §4-22 Purple·Black Use requirement (the source's purple
    // also accepts DexDorugoramon's `&[Purple]` digivolve line — `digivolve_line_ok` is containment).
    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple, Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    // The ≤Lv.6 [DexDorugoramon] digivolve target (in the trash, digivolves from a purple Lv.5).
    static DEXDORU: CardDef = CardDef {
        number: "T-DEXDORU",
        name: "デクスドルゴラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static DORUMON: CardDef = CardDef {
        number: "T-DORU",
        name: "ドルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DEATHXMON: CardDef = CardDef {
        number: "T-DXM",
        name: "デクスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn x_antibody_trait_and_dual_colors() {
        assert_eq!(CARD.colors, [Color::Purple, Color::Black]);
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体")
        ); // canonical hyphen so [X-Antibody]-trait consumers (e.g. BT20-100) match
    }

    // [Main]: a purple Lv.5 source digivolves into a Lv.6 [DexDorugoramon] in the trash with cost -4
    // (line cost 5 → pay 1); then this Option lands in the battle area. REVERT-PROOF on the -4.
    #[test]
    fn main_digivolves_from_trash_cost_minus_four_then_places() {
        let reg = Registry::new(vec![&CARD, &SRC5, &DEXDORU, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S5"])); // the purple Lv.5 source
        g.players[0].hand = vec!["BT20-097".into()];
        g.players[0].trash = vec!["T-DEXDORU".into()]; // the ≤Lv.6 [Dex] target
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw on digivolve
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // The source digivolved into DexDorugoramon (top is the Lv.6, Src5 buried).
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1
                && i.stack_top().map(String::as_str) == Some("T-DEXDORU")
                && i.stack().contains(&"T-S5".to_string())),
            "digivolved into the trash [DexDorugoramon]"
        );
        // use cost 3 + digivolve cost (5 - 4 = 1) = 4 paid (memory 5 → 1).
        assert_eq!(c.memory, 1, "use 3 + digivolve (5-4=1) → 4 paid");
        // The Option landed in the battle area (not the trash).
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT20-097")),
            "the Option was placed in the battle area"
        );
    }

    // Q1740: the −4 is a price, not a waiver. A Lv.4 source meets no printed line of the
    // Lv.5-only [DexDorugoramon], so only the Option's own use cost is paid. (The source keeps
    // both of the Option's colours so its own §4-22 use requirement is still met.)
    #[test]
    fn a_source_the_printed_line_rejects_is_not_offered() {
        static SRC4: CardDef = CardDef {
            number: "T-S4",
            name: "Src4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple, Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(6),
            ..CardDef::EMPTY
        };
        static SRC5: CardDef = CardDef {
            number: "T-S5",
            name: "Src5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(8),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC4, &SRC5, &DEXDORU, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        // [T-DEXDORU]'s only line wants a PURPLE Lv.5: iid 1 (Lv.4) is refused, iid 2 is not.
        g.players[0].battle.push(inst(1, &["T-S4"]));
        g.players[0].battle.push(inst(2, &["T-S5"]));
        g.players[0].hand = vec!["BT20-097".into()];
        g.players[0].trash = vec!["T-DEXDORU".into()];
        g.players[0].deck = vec!["T-FILL".into()];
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
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        !options.contains(&1),
                        "the Lv.4 the printed line rejects is not offered as a source"
                    );
                    let first = options.first().copied().expect("a source");
                    e.answer_choice(Answer::Iids(vec![first]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let refused = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("source on field");
        assert_eq!(refused.stack(), ["T-S4"], "the rejected source never moved");
        let usable = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the Lv.5");
        assert_eq!(usable.stack(), ["T-S5", "T-DEXDORU"]);
    }

    // [Main] declined: the digivolve gate is answered no → only the place happens (no digivolve).
    #[test]
    fn main_decline_only_places() {
        let reg = Registry::new(vec![&CARD, &SRC5, &DEXDORU, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S5"]));
        g.players[0].hand = vec!["BT20-097".into()];
        g.players[0].trash = vec!["T-DEXDORU".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 2, "only the use cost 3 paid (no digivolve)");
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-DEXDORU"),
            "the target stayed in trash"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT20-097")),
            "the Option still placed in the battle area"
        );
    }

    // §15-7-2: the printed 「戻すことで」 return rides the gate with the ＜Delay＞ trash; only the
    // free play is bought.
    #[test]
    fn the_delay_trash_precedes_the_dorumon_cost_choice() {
        let reg = Registry::new(vec![&CARD, &SRC5, &DEXDORU, &DORUMON, &DEATHXMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[0]
            .battle
            .push(inst(1, &["BT20-097"]).with_effect_placement());
        g.players[0].battle.push(inst(2, &["T-DORU", "T-DEXDORU"]));
        g.players[0].trash = vec!["T-DXM".into()];
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Bool(true)))),
            Answer::Indices(vec![0]),
        ];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT20-097".into()),
            0,
            crate::LiveEvent::WouldLeaveBoard {
                members: vec![crate::DepartureData {
                    iid: 2,
                    by_player: None,
                    battle: true,
                    kind: LeaveKind::default(),
                    facts: crate::CardAtEvent::capture(&g, &reg, 2),
                }],
            },
            When::WouldLeaveBoard,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let crate::OutcomeData::PaidSequence(crate::PaidContinuationData { cost, .. }) =
            CARD.effects[1].test_run(&ctx).expect("no pause")
        else {
            panic!("the ＜Delay＞ box pays before it plays");
        };
        assert!(
            cost.iter()
                .any(|o| matches!(o, crate::OpData::TrashOptionInBattle { iid: 1 })),
            "Delay pays before the return choice: {cost:?}"
        );
        assert!(
            !cost
                .iter()
                .any(|o| matches!(o, crate::OpData::PlayCardFromZone { .. })),
            "the free play is the benefit, never a cost: {cost:?}"
        );
    }

    // [All Turns] ＜Delay＞: when your [DexDorugoramon] battle-leaves, trash this Option, return its
    // [Dorumon] dvc to hand, play a [DeathXmon] from the trash for free.
    #[test]
    fn delay_returns_dorumon_and_plays_deathxmon() {
        let mut g = Game::new();
        g.turn = 1; // [All Turns] — fires on the opponent's turn too
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3; // p1's side (turn=1) — positive memory would end the turn and bar the attack
        g.next_iid = 30;
        // The placed Option (entered an earlier turn — the §16-17 lock is clear).
        g.players[0]
            .battle
            .push(inst(1, &["BT20-097"]).with_effect_placement());
        // p0's DexDorugoramon with a [Dorumon] digivolution card, suspended (a legal attack target).
        let mut dexd = inst(2, &["T-DORU", "T-DEXDORU"]);
        dexd.suspended = true;
        g.players[0].battle.push(dexd);
        g.players[0].trash = vec!["T-DXM".into()]; // a [DeathXmon] to play
        // p1's big attacker deletes the DexDorugoramon (12000 vs 13000).
        g.players[1].battle.push(inst(9, &["T-BIG"]));
        static BIG: CardDef = CardDef {
            number: "T-BIG",
            name: "Bigmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(7),
            dp: CardNumber::new(13000),
            play_cost: CardNumber::new(13),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DEXDORU, &DORUMON, &DEATHXMON, &FILLER, &BIG]);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 9,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut guard = 0;
        let mut saw_gate = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_gate = true;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { min: 0, .. } => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                other => panic!("unexpected {other:?}"),
            };
        }
        assert!(saw_gate, "the ＜Delay＞ gate was offered");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the DexDorugoramon was deleted"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-DORU"),
            "the [Dorumon] returned to hand"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DXM")),
            "a [DeathXmon] was played from the trash for free"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT20-097"),
            "the Option was trashed (＜Delay＞ cost)"
        );
    }

    // §15-7-5: with no [DeathXmon] in the trash the ＜Delay＞ gate is still offered, and saying yes
    // really pays both cost ops (the Option is trashed and the [Dorumon] comes back).
    #[test]
    fn the_delay_gate_is_offered_with_no_deathxmon_in_the_trash() {
        static BIG: CardDef = CardDef {
            number: "T-BIG",
            name: "Bigmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(7),
            dp: CardNumber::new(13000),
            play_cost: CardNumber::new(13),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DEXDORU, &DORUMON, &DEATHXMON, &FILLER, &BIG]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["BT20-097"]).with_effect_placement());
        let mut dexd = inst(2, &["T-DORU", "T-DEXDORU"]);
        dexd.suspended = true;
        g.players[0].battle.push(dexd);
        // The trash holds no [DeathXmon] — the benefit is empty.
        g.players[1].battle.push(inst(9, &["T-BIG"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 9,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&DELAY_GATE)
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
                        == Some(&DELAY_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { min: 0, .. } => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                other => panic!("unexpected {other:?}"),
            };
        }
        assert!(
            saw_gate,
            "the ＜Delay＞ gate was offered with an empty benefit"
        );
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT20-097"),
            "the ＜Delay＞ trash cost was really paid"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-DORU"),
            "the [Dorumon] return cost was really paid"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // [Security]: play a [Dorumon] from the trash for free, then add this card to the hand.
    #[test]
    fn security_plays_dorumon_then_adds_self_to_hand() {
        let reg = Registry::new(vec![&CARD, &DORUMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 30;
        // A real Lv.3 attacker (a Lv.2 isn't a legal attacker). The free [Security] play of [Dorumon]
        // from the trash has no §4-22 colour requirement (a free play bypasses the use-cost gate).
        g.players[0].battle.push(inst(1, &["T-DORU"])); // attacker (Lv.3)
        g.players[1].security = vec!["BT20-097".into()];
        g.players[1].trash = vec!["T-DORU".into()]; // a [Dorumon] to play
        g.players[1].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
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
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DORU")),
            "the [Dorumon] was played from the trash for free"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "BT20-097"),
            "this card was added to the hand"
        );
        assert!(
            !c.players[1].trash.iter().any(|x| x == "BT20-097"),
            "not trashed (added to hand instead)"
        );
    }

    // A SECOND [Dorumon] printing — so a test can tell which one paid the ＜Delay＞ cost.
    static DORUMON2: CardDef = CardDef {
        number: "T-DORU2",
        name: "ドルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // §15-10 / §15-11-1: with TWO [Dorumon] digivolution cards under the leaver, WHICH one is
    // returned to hand is the player's choice. Slot 0 is a non-qualifying filler, so the second
    // candidate is the THIRD slot — an answer read as a slot index would return the wrong card.
    #[test]
    fn the_player_chooses_which_dorumon_pays_the_delay() {
        static BIG: CardDef = CardDef {
            number: "T-BIG",
            name: "Bigmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(7),
            dp: CardNumber::new(13000),
            play_cost: CardNumber::new(13),
            ..CardDef::EMPTY
        };
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["BT20-097"]).with_effect_placement());
        let mut dexd = inst(2, &["T-FILL", "T-DORU", "T-DORU2", "T-DEXDORU"]);
        dexd.suspended = true;
        g.players[0].battle.push(dexd);
        g.players[0].trash = vec!["T-DXM".into()];
        g.players[1].battle.push(inst(9, &["T-BIG"]));
        let reg = Registry::new(vec![
            &CARD, &DEXDORU, &DORUMON, &DORUMON2, &DEATHXMON, &FILLER, &BIG,
        ]);
        let mut e = Engine::new(g, &reg);
        let mut candidates: Vec<CardId> = Vec::new();
        let mut r = e.act(Action::Attack {
            attacker: 9,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { options, .. }
                    if e.decision().unwrap().prompt.label.as_ref()
                        == Some(DORUMON_COST_PICK.text()) =>
                {
                    candidates = options.clone();
                    e.answer_choice(Answer::Indices(vec![1])) // the SECOND [Dorumon]
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseDigimon { min: 0, .. } => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                other => panic!("unexpected {other:?}"),
            };
        }
        assert_eq!(
            candidates,
            vec!["T-DORU".to_string(), "T-DORU2".to_string()],
            "both [Dorumon] digivolution cards were offered"
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-DORU2"),
            "the [Dorumon] the player chose returned to hand"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-DORU"),
            "the candidate the player did NOT choose stayed where it was"
        );
    }
}
