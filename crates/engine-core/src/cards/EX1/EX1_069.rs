//! EX1-069 Ultimate Connection!（究極のコネクション！！） — Black Option, play cost 1.
//! Effect: [Main] You may trash 1 level 5 Digimon card with [Cyborg] in its traits in your hand to
//!         ＜Draw 1＞ and gain 2 memory. (Draw 1 card from your deck.)
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//! Text override (Rule Changes ②, `docs/official-card-text-overrides.md`): the PRINT reads "gain 2
//! memory and ＜Draw 1＞"; official reordered the clause to fix the processing order (§15-1-2: a
//! single effect resolves in the ORDER WRITTEN, so the printed order IS the resolution order, not
//! typography), so the Effect above quotes the CURRENT text — `storage/cards.jsonl` still holds
//! the old print.
//!
//! - `[Main]` (`When::Main`, `ActiveAt::Hand`) + `[Security]` (`When::Security`, `ActiveAt::Security`)
//!   share ONE body (BT4-106 idiom). It is an OPTIONAL cost clause ("you MAY trash 1 … to gain …"):
//!   §15-7 gate-then-cost-then-benefit — a labeled yes/no gate (offered only when a level-5 [Cyborg]
//!   Digimon exists in hand), then a mandatory single pick of the card to trash, then the benefit
//!   (`Op::TrashFromHand` cost → `Op::Draw { 1 }` + `Op::GainMemory { 2 }`). "[Cyborg] in its traits"
//!   → a `CardFilter::with_trait("サイボーグ型")` digi-type criterion; "level 5" → `min_level(5)/max_level(5)`.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_069::TRASH_GATE;
use crate::decision::prompt::catalog::ex1_069::TRASH_PICK;

/// A level-5 Digimon card with [Cyborg] in its traits (the hand candidate / cost predicate).
fn is_lv5_cyborg(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(5)
        && crate::card_query::catalog::ex1_069::TRAIT_EXACT_1.matches(&d)
}

static ULTIMATE_CONNECTION_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| is_lv5_cyborg(d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &TRASH_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;

        Ok(Outcome::Sequence(vec![
            Op::Draw { player: p, n: 1 },
            Op::GainMemory {
                player: p,
                delta: 2,
            },
        ]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "EX1-069",
    name: "究極のコネクション！！",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(1),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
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
                "[Main] You may trash 1 level 5 Digimon card with [Cyborg] in its traits in your hand to gain 2 memory and ＜Draw 1＞. (Draw 1 card from your deck.)",
                "【メイン】自分の手札から、特徴に「サイボーグ型」を持つLv.5のデジモンカード1枚を破棄することで、メモリーを+2し、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
                "【主要】從我方手牌中，廢除1張擁有「生化型」特徵的Lv.5數碼寶貝卡，並記憶體+2，《1抽》（從我方的卡組中抽取1張卡片）。",
                "【主要】可从我方的手牌中，丢弃1张拥有“改造型”特征的Lv.5数码宝贝卡牌，并使内存值+2，且《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &ULTIMATE_CONNECTION_STAGES,
        }),
        Effect::staged(
            When::Security,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                stages: &ULTIMATE_CONNECTION_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BSRC: CardDef = CardDef {
        number: "T-BSRC",
        name: "Blacksrc",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A level-5 [Cyborg] Digimon — the valid cost card.
    static CYBORG5: CardDef = CardDef {
        number: "T-CYB5",
        name: "Cyborg5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::CYBORG],
        ..CardDef::EMPTY
    };
    // Level 5 but NOT [Cyborg] — not a candidate.
    static NONCYB5: CardDef = CardDef {
        number: "T-NC5",
        name: "NonCyb5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::MACHINE],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &BSRC, &CYBORG5, &NONCYB5])
    }

    // [Main]: pay the gate → trash the Lv.5 [Cyborg], gain 2 memory, draw 1.
    #[test]
    fn main_trashes_cyborg_for_memory_and_draw() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.turn_count = 2;
        g.phase = Phase::Main;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, "T-BSRC")); // §4-22 black source
        g.players[0].hand = vec!["EX1-069".into(), "T-CYB5".into()];
        g.players[0].deck = vec!["T-BSRC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])), // the sole Lv.5 [Cyborg] in hand
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-CYB5"),
            "the [Cyborg] was trashed (cost)"
        );
        // memory: 5 − 1 (use) + 2 (gain) = 6.
        assert_eq!(c.memory, 6, "−1 use +2 gain");
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "drew 1 (Option + Cyborg gone, +1 draw)"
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

    // No level-5 [Cyborg] in hand → the gate is never offered (the Option is still used + paid).
    #[test]
    fn no_cyborg_never_prompts() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.turn_count = 2;
        g.phase = Phase::Main;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, "T-BSRC"));
        g.players[0].hand = vec!["EX1-069".into(), "T-NC5".into()]; // Lv.5 but not [Cyborg]
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("d");
            assert_ne!(
                d.prompt.label.as_ref(),
                Some(TRASH_GATE.text()),
                "no gate without a candidate"
            );
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-NC5"),
            "the non-[Cyborg] stayed in hand"
        );
        assert_eq!(c.memory, 4, "only the −1 use cost was paid");
    }

    // box #1 [Security]: activates the shared body from a security check — the defender (p1) may
    // trash their own Lv.5 [Cyborg] to gain 2 memory and draw 1.
    #[test]
    fn security_activates_shared_body() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0; // p0 (the attacker's owner) is active
        g.turn_count = 2;
        g.phase = Phase::Main;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, "T-BSRC")); // the attacker
        g.players[1].hand = vec!["T-CYB5".into()]; // the defender's Lv.5 [Cyborg] cost card
        g.players[1].deck = vec!["T-BSRC".into()]; // the draw-1 target
        g.players[1].security = vec!["EX1-069".into()];
        let mem_before = crate::memory_from(&g, 1);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                _ => e.answer_choice(Answer::Indices(vec![0])), // the sole Lv.5 [Cyborg] in hand
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-CYB5"),
            "the defender's [Cyborg] was trashed (cost)"
        );
        assert_eq!(
            crate::memory_from(c, 1) - mem_before,
            2,
            "the defender gained 2 memory from the security-triggered body"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-BSRC"),
            "the defender drew 1"
        );
    }
}
