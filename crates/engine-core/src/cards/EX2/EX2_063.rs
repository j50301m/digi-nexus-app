//! EX2-063 Kazu Shioda（塩田博和） — Tamer / Black / play 3.
//! [Effect] [Start of Your Main Phase] If you have a Digimon with [Cyborg] or [Machine] in its
//!            traits in play, gain 1 memory.
//!          [All Turns] When one of your Digimon with [Cyborg] or [Machine] in its traits becomes
//!            suspended, you may suspend this Tamer to ＜Draw 1＞. (Draw 1 card from your deck.) Then,
//!            trash 1 card in your hand.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying its memory cost.
//!
//! References: §15-7.

use crate::card_query::catalog::ex2_063 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_063::SUSPEND_GATE;

/// A card whose (effective) traits include [Cyborg] or [Machine].
fn cyborg_or_machine(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex2_063::PRINTED_1.matches(&d)
        || crate::card_query::catalog::ex2_063::PRINTED_2.matches(&d)
}

/// Whether `player` controls a battle-area Digimon with [Cyborg]/[Machine] traits.
fn has_cyborg_machine_digimon<'registry>(
    game: Board<'_>,
    registry: impl RegistryRead<'registry>,
    player: Pid,
) -> bool {
    let registry = registry.read_registry();

    game.battle(player).any(|i| {
        top_card_def(game, registry, i.iid())
            .is_some_and(|d| d.is_digimon() && cyborg_or_machine(&d))
    })
}

fn start_of_main_gain_memory(ctx: &Ctx) -> RunResult {
    if !has_cyborg_machine_digimon(ctx.game, ctx.registry, ctx.controller) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

const WHEN_CYBORG_MACHINE_SUSPENDED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        let Event::Suspended { members } = &ctx.event else {
            return false;
        };
        if !members.iter().any(|m| {
            m.owner == ctx.controller
                && m.facts.is_digimon
                && (m.facts.matches_trait(&query::PRINTED_1)
                    || m.facts.matches_trait(&query::PRINTED_2))
        }) {
            return false;
        }
        // §15-7 cost = suspend THIS Tamer: unavailable if already suspended.
        if is_suspended(ctx.game, me) {
            return false;
        }

        // Suspend this Tamer and ＜Draw 1＞, then trash 1 card of the hand that draw produced (the
        // shared pick owns that prompt).
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::then_sequence(
                vec![Op::Draw {
                    player: ctx.controller,
                    n: 1,
                }],
                |ctx, _applied| Ok(ops_or_nothing(trash_one_in_hand(ctx)?)),
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX2-063",
    name: "塩田博和",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    play_cost: CardNumber::new(3),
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
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] If you have a Digimon with [Cyborg] or [Machine] in its traits in play, gain 1 memory.",
                "【自分のメインフェイズ開始時】特徴に「サイボーグ型」か「マシーン型」を持つ自分のデジモンがいるとき、メモリー+1。",
                "【我方主要階段開始時】場上存在我方擁有「生化型」或「機械型」特徵的數碼寶貝時，記憶體+1。",
                "【我方的主要阶段开始时】当我方的场上存在拥有“改造型”或“机械型”特征的数码宝贝时，内存值+1。",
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
                "[All Turns] When one of your Digimon with [Cyborg] or [Machine] in its traits becomes suspended, you may suspend this Tamer to ＜Draw 1＞. (Draw 1 card from your deck.) Then, trash 1 card in your hand.",
                "【お互いのターン】特徴に「サイボーグ型」か「マシーン型」を持つ自分のデジモンがレストしたとき、このテイマーをレストさせることで、≪1ドロー≫（自分のデッキからカードを1枚引く）。その後、自分の手札を1枚破棄する。",
                "【雙方回合】我方擁有「生化型」或「機械型」特徵的數碼寶貝休息時，使此馴獸師休息，並《1抽》（從我方的卡組中抽取1張卡片）。之後，廢除我方手牌1張。",
                "【双方的回合】当我方拥有“改造型”或“机械型”的数码宝贝转换为休息状态时，可将此驯兽师转换为休息状态，并《抽1张卡》（从我方的卡组上方抽取1张卡牌）。此后，丢弃1张我方的手牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_main_gain_memory(ctx),
            },
        ),
        Effect::staged(
            When::WhenSuspended,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_CYBORG_MACHINE_SUSPENDED_STAGES,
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

    // A [Cyborg] attacker that survives its battle.
    static CYBORG: CardDef = CardDef {
        number: "T-CYB",
        name: "Cybmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::CYBORG],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plnmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The [Cyborg]/[Machine] gate reads the field.
    #[test]
    fn cyborg_machine_gate() {
        let reg = Registry::new(vec![&CARD, &CYBORG, &PLAIN]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-PLN"]));
        assert!(
            !has_cyborg_machine_digimon(crate::CardBoard::test_full(&g, 0), &reg, 0),
            "no [Cyborg]/[Machine] yet"
        );
        g.players[0].battle.push(inst(2, &["T-CYB"]));
        assert!(
            has_cyborg_machine_digimon(crate::CardBoard::test_full(&g, 0), &reg, 0),
            "a [Cyborg] Digimon in play"
        );
    }

    // effect[0] [Start of Your Main Phase]: a [Cyborg] Digimon in play gains 1 memory.
    #[test]
    fn start_of_main_gains_memory_with_cyborg() {
        let reg = Registry::new(vec![&CARD, &CYBORG, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // AdvancePhase → Main fires [Start of Your Main Phase]
        g.turn_count = 3;
        g.memory = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-063"]));
        g.players[0].battle.push(inst(2, &["T-CYB"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::AdvancePhase, &[]);
        let c = e.committed();
        assert_eq!(c.phase, Phase::Main);
        assert_eq!(crate::memory_from(c, 0), 3, "gained 1 memory (2 → 3)");
    }

    // …and with only a trait-less Digimon in play it gains nothing.
    #[test]
    fn start_of_main_without_cyborg_gains_nothing() {
        let reg = Registry::new(vec![&CARD, &CYBORG, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.memory = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-063"]));
        g.players[0].battle.push(inst(2, &["T-PLN"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::AdvancePhase, &[]);
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            2,
            "no [Cyborg]/[Machine]"
        );
    }

    // effect[2] [Security]: the checked Kazu Shioda is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn; memory 0 keeps it from ending (§6-1-4)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-PLN"])); // the attacker
        g.players[0].security = vec!["EX2-063".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX2-063")),
            "the checked Tamer was played to the field"
        );
        assert_eq!(c.memory, 0, "…without paying its memory cost");
        assert!(c.players[0].security.is_empty(), "the security card left");
    }

    // [All Turns]: your [Cyborg] Digimon attacks (→ suspends) → you may suspend Kazu to draw + trash.
    #[test]
    fn cyborg_suspend_triggers_draw_trash() {
        let reg = Registry::new(vec![&CARD, &CYBORG, &WEAK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-063"])); // Kazu (unsuspended)
        let mut atk = inst(2, &["T-CYB"]);
        atk.entered_turn = 1; // not summoning-sick
        g.players[0].battle.push(atk);
        g.players[0].hand = vec!["T-PLN".into()];
        g.players[0].deck = vec!["T-PLN".into()];
        let mut weak = inst(9, &["T-WEAK"]);
        weak.suspended = true;
        g.players[1].battle.push(weak);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(9),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.suspended),
            Some(true),
            "Kazu was suspended as the cost"
        );
        assert!(
            !c.players[0].trash.is_empty(),
            "a card was trashed after the draw"
        );
    }
}
