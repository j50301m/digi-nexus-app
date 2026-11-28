//! EX12-038 Kokuwamon（コクワモン） — Digimon / Yellow / Lv.3 / DP 2000 / play 3 / Rookie / Data /
//!   [Machine]/[ME].
//! Digivolve: Yellow·Black Lv.2: Cost 0 (§4-24 two single-colour OR lines — the QA header + dump
//!   both print "YellowBlack 0 from Lv.2" despite the mono-yellow card colour).
//!   [Special Digivolution Condition] [Digivolve] Lv.2 w/[ME] trait: Cost 0.
//! [Effect]
//!   [On Play] By trashing 1 card with the [Mutant] or [ME] trait from your hand, ＜Draw 2＞.
//! [Inherited Effect]
//!   [When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -2000 DP for the turn.
//! [Security] (none)
//! (no official Q&A)
//!
//! - the printed digivolve line is Yellow AND Black (two single-colour OR lines, §4-24) + the SDC
//!   Lv.2 [ME] trait line — 3 lines total.
//! - effect[0] `[On Play]`: the §15-7 by-cost — `common::trash_one_in_hand_draw_two` (labeled
//!   yes/no gate, then the mandatory pick of a [Mutant]/[ME] hand card; no match ⇒ no offer;
//!   all-or-nothing: the draw only happens when the trash is paid).
//! - inherited `[When Attacking]` `[Once Per Turn]`: a MANDATORY pick (no "you may") of 1 opponent
//!   Digimon → -2000 DP `Duration::ThisTurn` ("for the turn"). No opponent Digimon ⇒ nothing (and
//!   the [Once Per Turn] is not spent).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_038::DEBUFF_PICK;
use crate::decision::prompt::catalog::ex12_038::TRASH_GATE;
use crate::decision::prompt::catalog::ex12_038::TRASH_PICK;

/// "1 card with the [Mutant] or [ME] trait".
fn mutant_or_me(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex12_038::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ex12_038::TRAIT_EXACT_2.matches(&d)
}

/// Inherited `[When Attacking]` `[Once Per Turn]`: 1 opponent Digimon gets -2000 DP for the turn.
fn inherited_debuff(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    else {
        return Ok(Outcome::Nothing); // no opponent Digimon — nothing to debuff
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -2000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX12-038",
    name: "コクワモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // §4-24: the printed Yellow·Black Lv.2 line = two single-colour OR lines (the QA header
        // is authoritative: Yellow AND Black despite the mono-yellow card colour).
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.2 w/[ME] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["ME"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MACHINE, crate::TypeTrait::ME],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターン1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -2000 DP for the turn.",
                "【アタック時】[ターン1回]ターン終了まで、相手のデジモン1体をDP-2000。",
                "【攻擊時】［每回合1次］在回合結束前，對方1隻數碼寶貝的DP值-2000。",
                "【攻击时】[每回合1次]直到回合结束为止，对方1只数码宝贝的DP-2000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] By trashing 1 card with the [Mutant] or [ME] trait from your hand, ＜Draw 2＞.",
                "【登場時】自分の手札から、特徴「突然変異型」/「ME」を持つカード1枚を破棄することで、≪2ドロー≫。",
                "【登場時】從我方手牌中，廢除1張擁有「突然變異型」/「ME」特徵的卡片，《2抽》。",
                "【登场时】可从我方的手牌中，丢弃1张拥有“突然变异型”/“ME”特征的卡牌，并《抽2张卡》。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &EffectStage::By(common::trash_one_in_hand_draw_two(
                    |_, d| mutant_or_me(d),
                    &TRASH_GATE,
                    &TRASH_PICK,
                )),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_debuff(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An [ME]-trait hand card — the on-play trash fodder (also a Lv.2 [ME] SDC source when fielded).
    static ME2: CardDef = CardDef {
        number: "T-ME2",
        name: "Memon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(1),
        traits: &[crate::TypeTrait::ME],
        ..CardDef::EMPTY
    };
    // A BLACK Lv.2 source with NO [ME] trait — only the Black standard line accepts it.
    static BLK2: CardDef = CardDef {
        number: "T-BLK2",
        name: "Blackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(1),
        traits: &[crate::TypeTrait::LESSER],
        ..CardDef::EMPTY
    };
    // A Lv.4 host so the INHERITED box is live (Kokuwamon buried).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_entered_turn(1)
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g
    }

    // [On Play]: paying the by-cost (trash the [ME] hand card) draws 2.
    #[test]
    fn on_play_trash_me_draws_two() {
        let reg = Registry::new(vec![&CARD, &ME2, &FILL]);
        let mut g = base();
        g.players[0].hand = vec!["EX12-038".into(), "T-ME2".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-ME2"),
            "the [ME] card was trashed"
        );
        assert_eq!(c.players[0].hand.len(), 2, "trashed 1, drew 2");
        assert_eq!(c.players[0].deck.len(), 1, "2 cards drawn");
    }

    // §15-7 all-or-nothing: declining the by-cost draws nothing.
    #[test]
    fn on_play_declined_no_draw() {
        let reg = Registry::new(vec![&CARD, &ME2, &FILL]);
        let mut g = base();
        g.players[0].hand = vec!["EX12-038".into(), "T-ME2".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline the gate
        }
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 1, "no trash, no draw");
        assert!(c.players[0].trash.is_empty());
    }

    // The QA-header standard line: a BLACK Lv.2 source (no [ME]) digivolves for the printed cost 0.
    #[test]
    fn black_lv2_source_qualifies_for_standard_line() {
        let reg = Registry::new(vec![&CARD, &BLK2, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-BLK2"]));
        g.players[0].hand = vec!["EX12-038".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .first()
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX12-038"),
            "digivolved off the Black Lv.2 source"
        );
        assert_eq!(c.memory, 5, "the Black standard line costs 0");
    }

    // Inherited [When Attacking]: the HOST's attack debuffs 1 opponent Digimon by -2000 for the turn.
    #[test]
    fn inherited_debuff_on_attack() {
        let reg = Registry::new(vec![&CARD, &HOST, &FOE, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX12-038", "T-HOST"]));
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            4000 - 2000,
            "the picked opponent Digimon got -2000 for the turn"
        );
    }
}
