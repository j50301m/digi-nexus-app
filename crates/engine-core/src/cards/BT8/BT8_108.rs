//! BT8-108 Mist Memory Boost!（ミスト・メモリーブースト！！） — Purple Option, play cost 3.
//! Effect: [Main] Trash the top 2 cards of your deck and ＜Draw 1＞. (Draw 1 card from your deck.)
//!         Then, place this card in your Battle Area.
//!         [Main] ＜Delay＞ (Trash this card in your battle area to activate the effect below. You
//!         can't activate this effect the turn this card enters play.)
//!         ・Gain 2 memory.
//! Inherited: (none)
//! Security: [Security] Place this card in its owner's battle area.
//!
//! Whole-card ownership. A8 ＜Delay＞ (the ST12-15 pattern):
//!
//! References: §16-17.

use crate::cards::prelude::*;

/// On-use `[Main]`: trash top 2 + draw 1, then place this Option in the battle area.
fn main_mist(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // 「自分のデッキを上から2枚破棄し、≪1ドロー≫。その後、このカードをバトルエリアに置く」 — no
    // 「〜ことで」／"by", so the deck trash is §15-6 processing, not a §15-7 cost: a deck shorter
    // than 2 does not stop the draw or the placement.
    Ok(Outcome::Sequence(vec![
        Op::TrashTopDeck { player: p, n: 2 },
        Op::Draw { player: p, n: 1 },
        Op::PlaceThisOptionInBattle,
    ]))
}

use crate::decision::prompt::catalog::bt8_108::DELAY_GATE;

/// In-battle ＜Delay＞ payload: trash this Option (the activation cost), then gain 2 memory.
const DELAY_PAYLOAD_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_iid) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-4: paying the ＜Delay＞ trash is the player's choice — the gate is the
        // run's first question.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 2,
            }]))
        }),
    }),
};

/// `[Security]`: place this card in its owner's battle area (the ＜Delay＞ then sits on it).
fn security_place(_ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle]))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-108",
    name: "ミスト・メモリーブースト！！",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-place",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Place this card in its owner's battle area.",
                "【セキュリティ】このカードをバトルエリアに置く。",
                "【安全區】將此卡片放置在戰鬥區。",
                "【安防】此卡牌置于战斗区。",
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
                "[Main] Trash the top 2 cards of your deck and ＜Draw 1＞. (Draw 1 card from your deck.) Then, place this card in your Battle Area.",
                "【メイン】自分のデッキを上から2枚破棄し、≪1ドロー≫（自分のデッキからカードを1枚引く）。その後、このカードをバトルエリアに置く。",
                "【主要】從我方卡組最上面廢除2張卡片，並《1抽》（從我方的卡組中抽取1張卡片）。之後，將此卡片放置在戰鬥區。",
                "【主要】丢弃我方卡组最上方的2张卡牌，并《抽1张卡》（从我方的卡组上方抽取1张卡牌）。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] ＜Delay＞ (Trash this card in your battle area to activate the effect below. You can't activate this effect the turn this card enters play.)・Gain 2 memory.",
                "【メイン】≪ディレイ≫（バトルエリアのこのカードを破棄することで、以下の効果を発揮する。この効果はこのカードを置いたターンには発揮できない）・メモリー+2。",
                "【主要】《延遲》（廢除戰鬥區的此張卡片，發揮以下的效果。此效果在放置的回合無法發揮）・記憶體+2。",
                "【主要】《延迟》（可从战斗区中丢弃此卡牌并发动以下效果。此效果无法在放置此卡牌的回合中发动）\n・内存值+2。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_mist(ctx),
        }),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_PAYLOAD_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_place(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PUR: CardDef = CardDef {
        number: "T-PUR",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main]: trash top 2 of deck, draw 1, then the Option lands in the battle area (locked this turn).
    #[test]
    fn main_trashes_two_draws_one_then_places_in_battle() {
        let reg = Registry::new(vec![&CARD, &PUR]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 100; // the placed Option gets a fresh iid
        g.players[0].battle.push(inst(1, "T-PUR")); // a purple field card (colour req)
        g.players[0].hand = vec!["BT8-108".into()];
        // deck (tail = top): top two trashed, third drawn.
        g.players[0].deck = vec![
            "T-PUR".into(),
            "T-PUR".into(),
            "T-PUR".into(),
            "T-PUR".into(),
        ];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-PUR").count(),
            2,
            "top 2 trashed"
        );
        assert_eq!(
            c.players[0].hand.iter().filter(|x| *x == "T-PUR").count(),
            1,
            "drew 1"
        );
        let opt = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT8-108"))
            .expect("the Option is in the battle area");
        assert!(opt.played_this_turn, "§16-17 same-turn lockout flag");
        // The ＜Delay＞ can't be activated the turn it entered play.
        let opt_iid = opt.iid;
        assert!(
            !legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: opt_iid })
        );
    }

    // ＜Delay＞ activation on a LATER turn: trash this Option, gain 2 memory.
    #[test]
    fn delay_activation_trashes_and_gains_two_memory() {
        let reg = Registry::new(vec![&CARD, &PUR]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 1;
        // The Option already sits in the battle area from a PRIOR turn (entered turn 1).
        let mut opt = inst(1, "BT8-108").with_effect_placement();
        opt.entered_turn = 1;
        g.players[0].battle.push(opt);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle); // the ＜Delay＞ gate
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Option trashed"
        );
        assert!(c.players[0].trash.iter().any(|x| x == "BT8-108"));
        assert_eq!(c.memory, 3, "gained 2 memory (1 → 3)");
    }

    // [Security]: places this card in its owner's battle area (no reveal/draw).
    #[test]
    fn security_places_the_option_in_battle() {
        let reg = Registry::new(vec![&CARD, &PUR]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, "T-PUR")); // p0 attacker
        g.players[1].security = vec!["BT8-108".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT8-108")),
            "[Security] placed the Option in the battle area"
        );
        assert!(
            !c.players[1].trash.iter().any(|x| x == "BT8-108"),
            "placed, not trashed"
        );
    }

    // §15-6, not §15-7: with only 1 card left in the deck the trash takes what it can and the draw
    // and the placement still happen (the printed line has no 「〜ことで」／"by").
    #[test]
    fn a_short_deck_still_draws_and_places() {
        let reg = Registry::new(vec![&CARD, &PUR]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, "T-PUR"));
        g.players[0].hand = vec!["BT8-108".into()];
        g.players[0].deck = vec!["T-PUR".into()]; // 1 card — the "trash 2" is short-paid
        let mut e = Engine::new(g, &reg);
        e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let c = e.committed();
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-PUR").count(),
            1,
            "the one card the deck had was trashed"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT8-108")),
            "the Option still reaches the battle area"
        );
    }

    // §15-7-4: declining the gate leaves the Option in the battle area and pays nothing.
    #[test]
    fn declining_the_delay_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &PUR]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 1;
        // The Option already sits in the battle area from a PRIOR turn (entered turn 1).
        let mut opt = inst(1, "BT8-108").with_effect_placement();
        opt.entered_turn = 1;
        g.players[0].battle.push(opt);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle); // decline the gate
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option stayed in the battle area"
        );
        assert!(!c.players[0].trash.iter().any(|x| x == "BT8-108"));
        assert_eq!(c.memory, 1, "no memory gained");
        assert!(
            legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "declining is not an activation — the ＜Delay＞ can still be declared"
        );
    }
}
