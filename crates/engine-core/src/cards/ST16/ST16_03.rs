//! ST16-03 Gabumon（ガブモン） — Purple Digimon, Lv.3, DP 1000, play cost 3, Rookie, [Reptile], Data.
//! Digivolve: Lv.2 Purple: Cost 0.
//! Effect: [Special Digivolution Condition] [Digivolve][Tsunomon]: Cost 0
//!         [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.
//! Inherited: [When Attacking][Once Per Turn] ＜Draw 1＞. (Draw 1 card from your deck.) Then,
//!           trash 1 card in your hand.
//! Security: (none)
//!
//! - digivolve: TWO lines — the printed purple Lv.2 cost-0 cost-area line, and the
//!   `[Special Digivolution Condition] [Digivolve][Tsunomon]: Cost 0`, a colourless `name_exact`
//!   line. The earlier note called the second redundant because "the only [Tsunomon] is itself a
//!   purple Lv.2"; **6 implemented [Tsunomon] are not purple** (BT15-002/BT5-002/EX9-002/ST2-01
//!   blue, BT24-003 yellow, EX4-003 black).
//! - effect[0] `[Start of Your Main Phase]` (A1 `When::StartOf(Phase::Main)`): if the opponent has
//!   a field Digimon, gain 1 memory. Turn-player-only (emitted by `advance_phase`). Mirror of
//!   ST15-02 Agumon's identically-worded effect.
//! - inherited `[When Attacking][Once Per Turn]` `When::WhenAttacking`: the shared
//!   `draw_one_then_trash_one` body (＜Draw 1＞ then trash 1 hand card).

use crate::cards::prelude::*;

fn start_of_main(ctx: &Ctx) -> RunResult {
    // §11-1: "if your opponent has a Digimon" — any opponent field Digimon (§4-3-1 incl. egg).
    if ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST16-03",
    name: "ガブモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 0,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            // The printed [Special Digivolution Condition] is a bare bracketed name: it states
            // NO colour and NO level, so this line carries neither. A level gate
            // here would be the pool talking, not the card — every [Tsunomon] happens to be a
            // Lv.2 today, and that is a dated fact, not a rule.
            colors: &[],
            level: None,
            cost: 0,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: Some("ツノモン"),
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::REPTILE],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.",
                "【自分のメインフェイズ開始時】相手のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在對方的數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若对方的场上存在数码宝贝，则内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] ＜Draw 1＞. (Draw 1 card from your deck.) Then, trash 1 card in your hand.",
                "【アタック時】[ターンに1回]≪1ドロー≫（自分のデッキからカードを1枚引く）。その後、自分の手札を1枚破棄する。",
                "【攻擊時】［每回合1次］《1抽》（從我方的卡組中抽取1張卡片）。之後，廢除我方手牌1張。",
                "【攻击时】[每回合1次]《抽1张卡》（从我方的卡组上方抽取1张卡牌）。此后，丢弃我方的1张手牌。",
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
                run: |ctx| start_of_main(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| draw_one_then_trash_one(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TSUNOMON: CardDef = CardDef {
        number: "ST16-01",
        name: "ツノモン",
        card_type: CardType::DigiEgg,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static PLAINEGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Plainegg",
        card_type: CardType::DigiEgg,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digivolves_from_any_purple_lv2_for_cost_0() {
        // Purple Lv.2 accepts either egg; Tsunomon also satisfies the separate name condition.
        // Choose the printed colour requirement even though both cost zero.
        let reg = Registry::new(vec![&CARD, &TSUNOMON, &PLAINEGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["ST16-01"])); // a Tsunomon
        g.players[0].battle.push(stack_of(2, &["T-EGG"])); // another purple Lv.2 egg
        g.players[0].hand = vec!["ST16-03".into()];
        g.players[0].deck = vec!["T-OPP".into()]; // for the §8-1-3 draw
        // Both purple Lv.2 eggs are legal digivolve sources (one printed line).
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                })
        );
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 2,
                })
        );
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().unwrap().prompt.intent,
            PickIntent::DigivolveCost
        );
        assert!(matches!(&e.decision().unwrap().kind,
            DecisionKind::ChooseMode { labels, .. } if labels.len() == 2));
        assert_eq!(e.answer_choice(Answer::Number(0)), StepResult::Idle);
        assert_eq!(e.committed().memory, 5, "cost 0 → memory unchanged");
        let inst = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .unwrap();
        assert_eq!(inst.stack_top().map(String::as_str), Some("ST16-03"));
    }

    #[test]
    fn start_of_main_gains_memory_when_opponent_has_a_digimon() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advancing one phase lands on Main → fires the trigger
        g.turn_count = 1;
        g.memory = 0;
        g.players[0].battle.push(stack_of(1, &["ST16-03"]));
        g.players[1].battle.push(stack_of(2, &["T-OPP"])); // opponent has a Digimon
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().phase, Phase::Main);
        assert_eq!(
            e.committed().memory,
            1,
            "[Start of Your Main Phase] gained 1 memory"
        );
    }

    #[test]
    fn start_of_main_no_gain_when_opponent_has_no_digimon() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 1;
        g.memory = 0;
        g.players[0].battle.push(stack_of(1, &["ST16-03"]));
        // opponent has NO field Digimon
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            0,
            "no opponent Digimon ⇒ no memory gain"
        );
    }

    // box #1 inherited [When Attacking][OPT] (real drive): Gabumon sits UNDER the attacking top, so
    // its inherited box runs — ＜Draw 1＞, then trash 1 card in hand.
    #[test]
    fn inherited_when_attacking_draws_then_trashes_one() {
        // An inert security card: a Tamer is trashed on a check (§13-1-8-2) — no security battle, so
        // the attacking stack survives and the trash holds only what this box put there.
        static SEC_TAMER: CardDef = CardDef {
            number: "T-STM",
            name: "Sectamer",
            card_type: CardType::Tamer,
            colors: &[Color::Purple],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPP, &SEC_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        // Gabumon is the DIGIVOLUTION card; T-OPP is the active top.
        let mut host = stack_of(1, &["ST16-03", "T-OPP"]);
        host.entered_turn = 1; // not summoning-sick
        g.players[0].battle.push(host);
        g.players[0].deck = vec!["T-OPP".into()]; // the ＜Draw 1＞
        g.players[1].security = vec!["T-STM".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Indices(vec![0])], // trash the just-drawn card (the only hand card)
        );
        let c = e.committed();
        assert!(c.players[0].deck.is_empty(), "＜Draw 1＞ took the deck top");
        assert!(
            c.players[0].hand.is_empty(),
            "and the hand card was trashed after"
        );
        assert_eq!(c.players[0].trash, vec!["T-OPP".to_string()]);
    }
}
