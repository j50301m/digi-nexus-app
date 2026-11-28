//! BT7-091 Koichi Kimura（木村輝一） — Purple Tamer, play cost 3.
//! Effect: [Security] Play this card without paying its memory cost.
//!         [On Play] ＜Draw 1＞. (Draw 1 card from your deck.) Then, trash 1 card in your hand.
//! Inherited: [On Deletion] Gain 1 memory.
//! Security: [Security] Play this card without paying its memory cost.
//!
//! Whole-card ownership: three boxes.
//! - effect[0] `[Security]`: play this Tamer for free (`Op::PlayThisSecurityCard`).
//! - effect[1] `[On Play]`: ＜Draw 1＞ then trash 1 hand card — the shared `common::draw_one_then_trash_one`
//!   body (the draw is step 1 and the trash picks from the hand it produced, so the just-drawn card
//!   is choosable; carries its own prompt).
//! - inherited `[On Deletion]` (`When::OnDeletion`, `ActiveAt::Inherited`, §15-8-3-5 — fires when the
//!   Digimon Koichi is buried under is deleted): gain 1 memory for the deleted card's controller
//!   (`ctx.controller`). Printed icons / inherited boxes are role-scoped; the keyword-free body just
//!   returns `Op::GainMemory`.

use crate::cards::prelude::*;

fn on_deletion(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-091",
    name: "木村輝一",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Gain 1 memory.",
                "【消滅時】メモリーを+1する。",
                "【消滅時】記憶體+1。",
                "【消灭时】内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[0],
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
            id: "main-r1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] ＜Draw 1＞. (Draw 1 card from your deck.) Then, trash 1 card in your hand.",
                "【登場時】≪1ドロー≫（自分のデッキからカードを1枚引く）。その後、自分の手札を1枚破棄する。",
                "【登場時】《1抽》（從我方的卡組中抽取1張卡片）。之後，廢除我方手牌1張。",
                "【登场时】《抽1张卡》（从我方的卡组上方抽取1张卡牌）。此后，丢弃我方的1张手牌。",
            ),
        },
    ],
    effects: &[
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
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| draw_one_then_trash_one(ctx),
            },
        ),
        // Inherited [On Deletion]: gain 1 memory (fires while buried under a deleted Digimon).
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HANDCARD: CardDef = CardDef {
        number: "T-HC",
        name: "Handmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DRAWCARD: CardDef = CardDef {
        number: "T-DC",
        name: "Drawmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A carrier Digimon to bury Koichi under (for the inherited [On Deletion]). Weak so it loses a
    // battle and is deleted.
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [On Play]: ＜Draw 1＞ then trash 1. Net hand size unchanged (drew 1, trashed 1); a card moved
    // to the trash.
    #[test]
    fn on_play_draws_one_then_trashes_one() {
        let reg = Registry::new(vec![&CARD, &HANDCARD, &DRAWCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT7-091".into(), "T-HC".into()];
        g.players[0].deck = vec!["T-DC".into()]; // the card ＜Draw 1＞ takes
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
                // Trash the original hand card (T-HC), keeping the just-drawn one.
                DecisionKind::ChooseCards { options, .. } => {
                    let idx = options.iter().position(|c| c == "T-HC").unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![idx]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // Started hand [Koichi, T-HC]; Koichi played (left hand), drew T-DC, trashed T-HC → hand = [T-DC].
        assert_eq!(
            c.players[0].hand,
            vec!["T-DC".to_string()],
            "drew 1, trashed the chosen hand card"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-HC"),
            "the trashed card moved to the trash"
        );
    }

    // Inherited [On Deletion]: a Digimon with Koichi buried under it is deleted in battle → its
    // controller gains 1 memory.
    #[test]
    fn inherited_on_deletion_gains_memory() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &BIG]);
        let mut g = Game::new();
        g.turn = 0; // your turn: your Digimon attacks and loses
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.next_iid = 30;
        // p0: a 3000 Digimon (CARRIER) with Koichi buried under it, attacking a suspended 9000.
        g.players[0]
            .battle
            .push(inst(1, &["BT7-091", "T-CAR"], false));
        g.players[1].battle.push(inst(10, &["T-BIG"], true));
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the carrier was deleted in battle"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            mem_before + 1,
            "the buried Koichi's inherited [On Deletion] gained 1 memory"
        );
    }

    // [Security]: play this Tamer for free off a security check.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["T-BIG"], false));
        g.players[1].security = vec!["BT7-091".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT7-091".to_string()]),
            "Koichi was played from security for free"
        );
    }
}
