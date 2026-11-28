//! BT6-108 Underworld's Call（呼応冥軍） — Purple Option, play cost 4.
//! Effect: When you trash this card in your hand using one of your effects, trigger ＜Draw 1＞.
//!         (Draw 1 card from your deck.)
//!         [Main] You may play 1 purple level 4 or lower Digimon card from your trash without paying
//!         its memory cost.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! - effect[0] (M5 self-in-trash reactor, `When::HandTrashedByEffect` + `ActiveAt::Hand`): when YOUR
//!   effect trashes THIS card from your hand, it (now in the trash) reacts with ＜Draw 1＞. The
//!   `ActiveAt::Hand` gate is the M5 self shape (BT6-078 idiom) — fired once per trashed
//!   copy with `iid: None`. `ctx.controller` is the trashing player.
//! - effect[1] `[Main]` (`ActiveAt::Hand`) / effect[2] `[Security]` (shared body): a gated "you may
//!   play 1 purple Lv≤4 Digimon from your trash without paying the cost"
//!   (`common::play_one_card_from_zones_gated`, Zone::Trash).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_108::PLAY_GATE;

fn purple_le4_digimon(def: LiveCard<'_>) -> bool {
    def.printed_card_type() == CardType::Digimon
        && def.printed_colors().contains(&Color::Purple)
        && def.is_level_at_most(4)
}

// M5 self-in-trash reactor: this card was just trashed from hand by an effect → ＜Draw 1＞.
fn self_trashed_draw(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

fn play_from_trash(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], purple_le4_digimon, &PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT6-108",
    name: "呼応冥軍",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(4),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[2],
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
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] You may play 1 purple level 4 or lower Digimon card from your trash without paying its memory cost.",
                "【メイン】自分のトラッシュから、紫のLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【主要】從我方廢卡區中，1張紫色Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【主要】可以从我方的废弃区中，不支付费用登场1张等级不高于Lv.4的紫色数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When you trash this card in your hand using one of your effects, trigger ＜Draw 1＞. (Draw 1 card from your deck.)",
                "自分の効果でこのカードが手札から破棄されたとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
                "因我方的效果而使這張卡片從卡牌中被廢除時，《1抽》（從我方的卡組中抽取1張卡片）。",
                "当因我方的效果从手牌中丢弃此卡牌时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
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
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| play_from_trash(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_from_trash(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PURPLE_LV4: CardDef = CardDef {
        number: "T-P4",
        name: "Purple4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // §4-22 colour source: a purple Digimon for p0 so this purple Option can be USED. Distinct
    // from T-P4 so the "played from trash" assertion stays unambiguous.
    static PURPLE_SRC: CardDef = CardDef {
        number: "T-PSRC",
        name: "Purplesrc",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Main] Digimon that trashes hand index 0 — the choke that fires HandTrashedByEffect.
    static TRASHER: CardDef = CardDef {
        number: "T-TRSH",
        name: "Trashmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashFromHand {
                            player: ctx.controller,
                            indices: vec![0],
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // M5 self-reactor: when an effect trashes this card from hand, draw 1.
    #[test]
    fn self_trashed_from_hand_draws_one() {
        let reg = Registry::new(vec![&CARD, &TRASHER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(stack_of(2, &["T-TRSH"])); // the trasher
        g.players[0].hand = vec!["BT6-108".into()]; // this card at index 0 — gets trashed
        g.players[0].deck = vec!["T-FILL".into()]; // draw fodder
        let mut e = Engine::new(g, &reg);
        // The trasher trashes BT6-108 from hand → its self-reactor draws 1.
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT6-108"),
            "the Option was trashed"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-FILL"),
            "drew 1 (self-reactor)"
        );
    }

    // [Main]: gated play of a purple Lv≤4 Digimon from the trash for free.
    #[test]
    fn main_plays_purple_lv4_from_trash_free() {
        let reg = Registry::new(vec![&CARD, &PURPLE_LV4, &PURPLE_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT6-108".into()];
        g.players[0].battle.push(stack_of(1, &["T-PSRC"])); // purple colour source for §4-22
        g.players[0].trash = vec!["T-P4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-P4".to_string()]),
            "the purple Lv4 was played from the trash"
        );
    }

    // [Security]: activate [Main] — play a purple Lv≤4 from trash free.
    #[test]
    fn security_runs_main() {
        let reg = Registry::new(vec![&CARD, &PURPLE_LV4, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        g.players[1].battle.push(stack_of(1, &["T-FILL"]));
        g.players[0].security = vec!["BT6-108".into()];
        g.players[0].trash = vec!["T-P4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-P4".to_string()]),
            "the [Security] played a purple Lv4 from the trash"
        );
    }
}
