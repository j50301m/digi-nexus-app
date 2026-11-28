//! BT4-089 Plutomon（プルートモン） — Purple Digimon, Lv.6, DP 12000, play cost 13, Mega, [Shaman], Virus.
//! Digivolve: cost 4 from a Lv.5 Purple.
//! Effect: [When Digivolving] Trigger ＜Draw 2＞. (Draw 2 cards from your deck.) Then, you may use a
//!           purple Option card with a memory cost of 6 or less in your hand without paying its
//!           memory cost.
//! Inherited: (none)
//! Security: (none)
//!
//! `[When Digivolving]` (`When::WhenDigivolving`): ＜Draw 2＞, then "you may use 1 purple Option ≤6
//! from your hand without paying the cost". Two steps: the draw is step 1, and the "Then" half runs
//! as a continuation on the hand the draw left (Q1494), so a just-drawn Option is a candidate.
//! `common::free_option_use_step` builds the candidate set (Option cards in hand passing the
//! predicate AND `Ctx::option_usable_free` — the §4-22 colour requirement met/waived), offers a
//! labeled yes/no then the mandatory pick, and emits `Op::UseOptionFree { discount: None }`. The
//! predicate matches a purple Option card with a printed cost ≤ 6.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_089::USE_PICK;

fn purple_option_le6(ctx: &Ctx, def: LiveCard<'_>) -> bool {
    def.is_option_card()
        && def.option_has_color(Color::Purple)
        && ctx
            .option_use_cost(ctx.controller, CardZone::Hand, &def)
            .matches(|cost| cost <= 6)
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::Draw {
            player: ctx.controller,
            n: 2,
        }],
        move |ctx, _applied| {
            let mut ops = Vec::new();
            free_option_use_step(
                ctx,
                FreeOptionSources::Hand,
                &mut ops,
                |d| purple_option_le6(ctx, d),
                &USE_PICK,
            )?;
            Ok(ops_or_nothing(ops))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT4-089",
    name: "プルートモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(13),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 4,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::SHAMAN],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] Trigger ＜Draw 2＞. (Draw 2 cards from your deck.) Then, you may use a purple Option card with a memory cost of 6 or less in your hand without paying its memory cost.",
            "【進化時】≪2ドロー≫（自分のデッキからカードを2枚引く）。その後、自分の手札から、紫の使用コスト6以下のオプションカード1枚をコストを支払わずに使用できる。",
            "【進化時】《2抽》（從我方的卡組中抽取2張卡片）。之後，從我方手牌中，1張消耗值6以下的紫色行動卡不需耗費消耗值即可使用。",
            "【进化时】《抽2张卡》（从我方的卡组上方抽取2张卡牌）。此后，可以从我方的手牌中，不支付费用使用1张费用不高于6的紫色选项卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A purple Option (cost 5) whose [Main] draws 1 — the use canary.
    static POPT: CardDef = CardDef {
        number: "T-POPT",
        name: "Purple Option",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(5),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Q1494: "Then" resolves after ＜Draw 2＞ — an Option still in the DECK when the box started is
    // a candidate once the draw put it in hand.
    #[test]
    fn a_just_drawn_option_is_a_candidate_for_the_then_half() {
        let reg = Registry::new(vec![&CARD, &LV5, &POPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(1, &["T-LV5"]));
        g.players[0].hand = vec!["BT4-089".into()]; // nothing usable in hand yet
        // The deck TOP is the last slot: §8-1-3 takes one, ＜Draw 2＞ takes the Option, and the
        // Option's own draw takes the last.
        g.players[0].deck = vec![
            "T-LV5".into(),
            "T-POPT".into(),
            "T-LV5".into(),
            "T-LV5".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    let pos = options.iter().position(|c| c == "T-POPT").unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![pos]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-POPT"),
            "the just-drawn Option was offered and used"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-POPT"),
            "it left the hand"
        );
    }

    // [When Digivolving]: Draw 2, then use a purple Option ≤6 from hand for free.
    #[test]
    fn digivolving_draws_two_then_uses_purple_option_free() {
        let reg = Registry::new(vec![&CARD, &LV5, &POPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(1, &["T-LV5"])); // purple Lv.5 source (§4-22 colour)
        g.players[0].hand = vec!["BT4-089".into(), "T-POPT".into()];
        g.players[0].deck = vec!["T-POPT".into(), "T-POPT".into(), "T-POPT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        ); // use gate yes
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle); // use the purple option
        let c = e.committed();
        // The option was used for free (memory unchanged by it) and trashed (§9-1-5).
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-POPT"),
            "the option was used + trashed"
        );
    }
    #[test]
    fn free_option_selection_is_hand_only_even_with_an_identical_stored_copy() {
        let reg = Registry::new(crate::cards::all_cards());
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 10;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT4-089".into(), "BT2-108".into()];
        g.players[0].deck = vec!["ST1-03".into(); 8];
        g.players[0]
            .battle
            .push(Instance::new(1, vec!["ST6-11".into()]));
        g.players[0]
            .battle
            .push(Instance::new(2, vec!["BT2-108".into(), "BT2-090".into()]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision
        );
        match e.decision().unwrap().kind.selection_kind() {
            DecisionKind::ChooseCards { options, zones, .. } => {
                assert_eq!(options, &["BT2-108"]);
                assert_eq!(zones, &[CardZone::Hand]);
            }
            other => panic!("unexpected decision: {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        assert_eq!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .stack(),
            vec!["BT2-108", "BT2-090"]
        );
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|c| c == "BT2-108")
        );
    }
}
