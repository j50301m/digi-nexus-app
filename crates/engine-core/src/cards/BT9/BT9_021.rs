//! BT9-021 Jellymon（ジェリーモン） — Blue Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Mollusk], Data.
//! Digivolve: Blue Lv.2: Cost 0.
//! Effect: [Your Turn][Once Per Turn] When you play a blue Tamer, ＜Draw 1＞. (Draw 1 card from your
//!         deck.)
//! Inherited: [Your Turn][Once Per Turn] When an effect adds a card to your hand, return 1 of your
//!         opponent's level 3 Digimon to its owner's hand.
//! Security: (none)
//!
//! References: Q1823, Q1824, §15-14-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_021::RETURN_PICK;

fn on_blue_tamer_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.tamer_plays().any(|play| {
        let &CardPlayFacts {
            player, ref iid, ..
        } = play.receipt();
        // "[Your Turn] when YOU play a blue Tamer".
        if player != ctx.controller || ctx.game.turn() != ctx.controller {
            return false;
        }
        let is_blue =
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| d.has_color(Color::Blue));
        if !is_blue {
            return false;
        }
        true
    })
}

fn on_blue_tamer_played(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

fn inherited_card_added_return_lv3(ctx: &Ctx) -> RunResult {
    // "[Your Turn]": only on the controller's own turn.
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    // The broadcast fires for whoever's hand grew; this carrier reacts only when it was MY hand.
    let Event::CardAddedToHand { player, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if player != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    // "return 1 of your opponent's level 3 Digimon" — a mandatory labeled pick.
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().min_level(3).max_level(3),
        false,
        &RETURN_PICK,
    )?
    else {
        return Ok(Outcome::Nothing); // no level-3 opponent Digimon → nothing
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-021",
    name: "ジェリーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MOLLUSK],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When you play a blue Tamer, ＜Draw 1＞. (Draw 1 card from your deck.)",
                "【自分のターン】[ターンに1回]青の自分のテイマーが登場したとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
                "【我方回合】［每回合1次］我方的藍色馴獸師登場時，《1抽》（從我方的卡組中抽取1張卡片）。",
                "【我方的回合】[每回合1次]当我方的蓝色驯兽师登场时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When an effect adds a card to your hand, return 1 of your opponent’s level 3 Digimon to its owner’s hand.",
                "【自分のターン】[ターンに1回]自分の手札が効果で増えたとき、Lv.3の相手のデジモン1体を手札に戻す。",
                "【我方回合】［每回合1次］我方的手牌因效果增加時，將對方1隻Lv.3的數碼寶貝放回手牌。",
                "【我方的回合】[每回合1次]当我方的手牌因效果而增加时，将对方1只Lv.3的数码宝贝放回到其手牌中。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenTamerPlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(on_blue_tamer_played_trigger)),
                run: |ctx| on_blue_tamer_played(ctx),
            },
        ),
        Effect::new(
            When::CardAddedToHand,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_card_added_return_lv3(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE_TAMER: CardDef = CardDef {
        number: "T-BT",
        name: "Bluetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static RED_TAMER: CardDef = CardDef {
        number: "T-RT",
        name: "Redtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static LV3: CardDef = CardDef {
        number: "T-L3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV4: CardDef = CardDef {
        number: "T-L4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A 5000-DP carrier so the buried Jellymon (inherited box) sits in a real attacking stack.
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        // A [Main] that draws 1 (an effect that adds a card to the controller's hand → fires the
        // buried Jellymon's CardAddedToHand reactor).
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10; // deep so a Tamer play never flips the turn mid-action
        g.next_iid = 50;
        g
    }

    // effect[0]: playing a BLUE Tamer on your turn draws 1 (isolated via a no-Jellymon control).
    #[test]
    fn blue_tamer_play_draws_one() {
        let reg = Registry::new(vec![&CARD, &BLUE_TAMER, &FILLER]);
        let mut g = base_game();
        g.next_iid = 10;
        g.players[0].battle.push(stack_of(1, &["BT9-021"]));
        g.players[0].hand = vec!["T-BT".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let with_j = e.committed().players[0].hand.len();

        let reg2 = Registry::new(vec![&CARD, &BLUE_TAMER, &FILLER]);
        let mut g2 = base_game();
        g2.players[0].hand = vec!["T-BT".into()];
        g2.players[0].deck = vec!["T-FILL".into()];
        let mut e2 = Engine::new(g2, &reg2);
        assert_eq!(
            e2.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(
            with_j,
            e2.committed().players[0].hand.len() + 1,
            "Jellymon drew exactly 1"
        );
    }

    // effect[0]: a RED Tamer is not blue → no draw.
    #[test]
    fn red_tamer_play_does_not_draw() {
        let reg = Registry::new(vec![&CARD, &RED_TAMER, &FILLER]);
        let mut g = base_game();
        g.next_iid = 10;
        g.players[0].battle.push(stack_of(1, &["BT9-021"]));
        g.players[0].hand = vec!["T-RT".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let with_j = e.committed().players[0].hand.len();

        let reg2 = Registry::new(vec![&CARD, &RED_TAMER, &FILLER]);
        let mut g2 = base_game();
        g2.players[0].hand = vec!["T-RT".into()];
        g2.players[0].deck = vec!["T-FILL".into()];
        let mut e2 = Engine::new(g2, &reg2);
        assert_eq!(
            e2.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(
            with_j,
            e2.committed().players[0].hand.len(),
            "a red Tamer draws nothing"
        );
    }

    // An aura that makes every friendly card ALSO blue on the board (§2-2, the Q1728
    // "gained colour" — a current fact the print cannot see).
    static BLUE_AURA: CardDef = CardDef {
        number: "T-AURA-B",
        name: "Blue Aura",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(0),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourAll,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::AddColor(Color::Blue)]),
        }],
        ..CardDef::EMPTY
    };

    // Regression: "when you play a blue Tamer" is judged by the played Tamer's CURRENT
    // colour. A printed-red Tamer the board makes blue IS a blue Tamer — the draw fires. (The
    // printed read answered "red" and drew nothing.)
    #[test]
    fn playing_a_tamer_that_is_blue_only_by_board_effect_draws_one() {
        let reg = Registry::new(vec![&CARD, &RED_TAMER, &FILLER, &BLUE_AURA]);
        let mut g = base_game();
        g.next_iid = 10;
        g.players[0].battle.push(stack_of(1, &["BT9-021"]));
        g.players[0].battle.push(stack_of(2, &["T-AURA-B"]));
        g.players[0].hand = vec!["T-RT".into()]; // printed RED
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert!(
            c.players[0].deck.is_empty() && c.players[0].hand.len() == 1,
            "the played Tamer is blue NOW, so Jellymon drew the deck's one card"
        );
    }

    // inherited CardAddedToHand: a [Main] that draws (adds to hand) returns an opponent level-3 Digimon.
    #[test]
    fn inherited_returns_opponent_lv3_on_card_added() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &LV3, &FILLER]);
        let mut g = base_game();
        // carrier over a buried Jellymon (the inherited box's carrier).
        g.players[0].battle.push(stack_of(1, &["BT9-021", "T-CAR"]));
        g.players[0].deck = vec!["T-FILL".into()]; // the draw source
        g.players[1].battle.push(stack_of(10, &["T-L3"])); // a level-3 opponent
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "lv3 opponent bounced"
        );
    }

    // inherited: a level-4 opponent is NOT a valid target → nothing returned.
    #[test]
    fn inherited_ignores_non_lv3() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &LV4, &FILLER]);
        let mut g = base_game();
        g.players[0].battle.push(stack_of(1, &["BT9-021", "T-CAR"]));
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(stack_of(10, &["T-L4"])); // level 4 — not eligible
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "lv4 stays"
        );
    }
}
