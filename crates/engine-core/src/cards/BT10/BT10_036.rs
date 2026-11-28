//! BT10-036 Kyubimon（キュウビモン） — Yellow Digimon, Lv.4, DP 5000, play cost 6, Champion, [Mysterious Beast], Data.
//! Digivolve: Yellow Lv.3: Cost 2.
//! Effect: [When Digivolving] You may activate 1 of the effects below.
//!         ・Return 1 Option card with [Plug-In] in its name from your trash to your hand.
//!         ・By trashing 1 Option card with [Plug-In] in its name in your hand, ＜Draw 2＞.
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[0] `[When Digivolving]`: a §15-9 "you may activate 1 of" — a labeled mode pick over the
//!   sub-effects that are actually possible (a trash [Plug-In] Option for mode A, a hand [Plug-In]
//!   Option for mode B). With both possible the player picks; with one possible only that sub-effect's
//!   pick is offered; with neither possible nothing happens. The whole thing is optional, so each
//!   available mode and its target are offered in one decision (the player may decline outright).
//!   "[Plug-In] in its name" = `name_contains("プラグイン")`, alias-aware.

use crate::card_query::catalog::bt10_036 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_036::DRAW_TRASH_PICK;
use crate::decision::prompt::catalog::bt10_036::MODE_PROMPT;

use crate::decision::prompt::catalog::bt10_036::MODE_DRAW;
use crate::decision::prompt::catalog::bt10_036::MODE_RETURN;

fn plug_in_option(d: LiveCard<'_>) -> bool {
    d.is_option_card() && d.matches_option_name(&query::PRINTED_1)
}

// Both modes expose their target in the same optional decision. Only the draw route pays a cost.
const WHEN_DIGIVOLVING_STAGES: EffectStage =
    EffectStage::SelectionAlternative(SelectionAlternative {
        prompt: &MODE_PROMPT,
        processing: (
            &MODE_RETURN,
            ProcessingSelection::ReturnTrashToHand {
                accept: plug_in_option,
            },
        ),
        payment: (
            &MODE_DRAW,
            SelectionPayment::trash_hand(
                CostClauseId::By(0),
                |_, d| plug_in_option(d),
                &DRAW_TRASH_PICK,
                &EffectStage::Process(|ctx, _| {
                    Ok(Outcome::Sequence(vec![Op::Draw {
                        player: ctx.controller,
                        n: 2,
                    }]))
                }),
            ),
        ),
    });

pub static CARD: CardDef = CardDef {
    number: "BT10-036",
    name: "キュウビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MYSTERIOUS_BEAST],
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
            "[When Digivolving] You may activate 1 of the effects below.・Return 1 Option card with [Plug-In] in its name from your trash to your hand.・By trashing 1 Option card with [Plug-In] in its name in your hand, ＜Draw 2＞. (Draw 2 cards from your deck.)",
            "【進化時】以下の効果から1つを選んで発揮できる。・自分のトラッシュから、名称に「プラグイン」を含むオプションカード1枚を手札に戻す。・自分の手札から名称に「プラグイン」を含むオプションカード1枚を破棄することで、≪2ドロー≫（自分のデッキからカードを2枚引く）。",
            "【進化時】可以選擇並發揮以下其中1項效果。・從我方廢卡區中，將1張名稱包含「外掛程式」的行動卡放回手牌。・從我方手牌中，廢除1張名稱包含「外掛程式」的行動卡，《2抽》（從我方的卡組中抽取2張卡片）。",
            "【进化时】可以选择以下的1个效果发动。\n·从我方的废弃区中，将1张名称中包含“插件”的选项卡牌放回到手牌中。\n·可从我方的手牌中丢弃1张名称中包含“插件”的选项卡牌，并《抽2张卡》（从我方的卡组上方抽取2张卡牌）。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenDigivolving,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &WHEN_DIGIVOLVING_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC3: CardDef = CardDef {
        number: "T-SRC3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PLUGIN: CardDef = CardDef {
        number: "T-PLUG",
        name: "攻撃プラグインV",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn digivolve<'a>(reg: &'a Registry, g: Game) -> Engine<'a> {
        let mut e = Engine::new(g, reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseCards { .. } | DecisionKind::ChooseGrouped { .. } => {
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        e
    }

    // Only a trash [Plug-In] → mode A only: return it to hand (no mode pick).
    #[test]
    fn return_mode_only_returns_plug_in_from_trash() {
        let reg = Registry::new(vec![&CARD, &SRC3, &PLUGIN, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle = vec![inst(1, &["T-SRC3"])];
        g.players[0].hand = vec!["BT10-036".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        g.players[0].trash = vec!["T-PLUG".into()];
        let e = digivolve(&reg, g);
        assert!(
            e.committed().players[0].hand.iter().any(|x| x == "T-PLUG"),
            "the [Plug-In] Option was returned from trash to hand"
        );
    }

    // Only a hand [Plug-In] → mode B only: trash it, draw 2.
    #[test]
    fn draw_mode_only_trashes_plug_in_and_draws_two() {
        let reg = Registry::new(vec![&CARD, &SRC3, &PLUGIN, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle = vec![inst(1, &["T-SRC3"])];
        // The Kyubimon (idx 0 to digivolve) + a hand [Plug-In] to trash.
        g.players[0].hand = vec!["BT10-036".into(), "T-PLUG".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()]; // §8-1-3 + Draw 2
        let e = digivolve(&reg, g);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-PLUG"),
            "the hand [Plug-In] was trashed as the cost"
        );
        // hand started with [Kyubimon, Plug-In]; Kyubimon digivolved away, Plug-In trashed; +1 §8-1-3
        // draw +2 from the effect = 3 drawn fillers.
        assert_eq!(
            c.players[0].hand.iter().filter(|x| *x == "T-FILL").count(),
            3,
            "drew 1 (digivolve bonus) + 2 (effect)"
        );
    }

    // No [Plug-In] anywhere → nothing happens (only the §8-1-3 digivolution draw).
    #[test]
    fn no_plug_in_does_nothing() {
        let reg = Registry::new(vec![&CARD, &SRC3, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle = vec![inst(1, &["T-SRC3"])];
        g.players[0].hand = vec!["BT10-036".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let e = digivolve(&reg, g);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT10-036"),
            "Kyubimon digivolved onto the source"
        );
        // Only 1 filler drawn (the §8-1-3 bonus); the effect added nothing.
        assert_eq!(
            c.players[0].hand.iter().filter(|x| *x == "T-FILL").count(),
            1,
            "no [Plug-In] → no extra draw / return"
        );
    }
    #[test]
    fn both_modes_share_one_optional_selection_and_reject_mixed_answers() {
        let reg = Registry::new(vec![&CARD, &SRC3, &PLUGIN, &FILLER]);
        for selection in [None, Some(0), Some(1)] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = 6;
            g.next_iid = 30;
            g.players[0].battle = vec![inst(1, &["T-SRC3"])];
            g.players[0].hand = vec!["BT10-036".into(), "T-PLUG".into()];
            g.players[0].trash = vec!["T-PLUG".into()];
            g.players[0].deck = vec!["T-FILL".into(); 3];
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1
                }),
                StepResult::AwaitDecision
            );
            while let Some(DecisionKind::ChoosePendingEffect { options }) =
                e.decision().map(|d| &d.kind)
            {
                let answer = Answer::Number(options.len() as i32);
                assert_eq!(e.resume(answer), StepResult::AwaitDecision);
            }
            let decision = e.decision().expect("combined decision").clone();
            assert!(matches!(decision.kind, DecisionKind::Optional { .. }));
            let DecisionKind::ChooseGrouped { zones, combos, .. } = decision.kind.selection_kind()
            else {
                panic!("one grouped selection");
            };
            assert_eq!(zones, &[CardZone::Trash, CardZone::Hand]);
            assert_eq!(combos, &[vec![0], vec![1]]);
            let snapshot = e.snapshot();
            e.resume(Answer::Optional(Some(Box::new(Answer::Indices(vec![
                0, 1,
            ])))));
            assert_eq!(
                e.decision().expect("invalid selection keeps decision").kind,
                decision.kind
            );
            assert_eq!(e.game().players[0].trash.len(), 1);
            e = Engine::restore(snapshot, &reg);
            assert_eq!(
                e.resume(Answer::Optional(
                    selection.map(|index| Box::new(Answer::Indices(vec![index])))
                )),
                StepResult::Idle
            );
            let board = e.committed();
            match selection {
                None => {
                    assert_eq!(board.players[0].trash.len(), 1);
                    assert_eq!(board.players[0].hand.len(), 2);
                }
                Some(0) => {
                    assert!(board.players[0].trash.is_empty());
                    assert_eq!(board.players[0].hand.len(), 3);
                }
                Some(1) => {
                    assert_eq!(board.players[0].trash.len(), 2);
                    assert_eq!(board.players[0].hand, vec!["T-FILL".to_string(); 3]);
                }
                _ => unreachable!(),
            }
        }
    }
}
