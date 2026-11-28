//! BT13-031 MirageGaogamon（ミラージュガオガモン） — Digimon / Blue / Lv.6 / DP 12000 / play 12 / digivolve Blue 4 from Lv.5
//! Traits: Beast Knight · Form Mega · Attribute Data
//! [Effect]
//!   ＜Evade＞ (When this Digimon would be deleted, you may suspend it to prevent that deletion).
//!   [When Digivolving] Return 1 of your opponent's Tamers to the hand.
//!   [All Turns][Once Per Turn] When an effect adds cards to your opponent's hand, you may play 1
//!     [Thomas H. Norstein] from your hand without paying the cost.
//! [Inherited] (none)
//! [Security] (none)

use crate::card_query::catalog::bt13_031 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_031::PLAY_GATE;
use crate::decision::prompt::catalog::bt13_031::RETURN_PICK;

/// "[Thomas H. Norstein]" Tamer (off-field hand read on the printed def).
fn thomas(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer && query::NAME_EXACT_1.matches(&d)
}

/// [When Digivolving]: return 1 opponent Tamer to the hand.
fn when_digivolving_return_tamer(ctx: &Ctx) -> RunResult {
    let opp_tamers = ctx.all_digimons(Filter::opponent_digimon().card_type(Some(CardType::Tamer)));
    if opp_tamers.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) = ctx
        .pick_from_iids_prompt(opp_tamers, 1, 1, &RETURN_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid }]))
}

/// [All Turns][Once Per Turn]: when an effect adds cards to the OPPONENT's hand, you may play 1
/// [Thomas H. Norstein] from your hand for free. `When::OpponentCardAddedToHand` is delivered to
/// the carrier's controller (the hand-grower's opponent); defensively re-check.
fn opp_hand_grew_play_thomas(ctx: &ActivationCtx) -> RunResult {
    let Event::CardAddedToHand { player, count } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if player == ctx.controller || count == 0 {
        return Ok(Outcome::Nothing);
    }
    common::play_one_card_from_zones_gated(ctx, &[Zone::Hand], thomas, &PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT13-031",
    name: "ミラージュガオガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEAST_KNIGHT],
    properties: &[Property::Evade],
    effect_texts: &[
        EffectText {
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
                "[When Digivolving] Return 1 of your opponent’s Tamers to the hand.",
                "【進化時】相手のテイマー1体を手札に戻す。",
                "【進化時】將對方1隻馴獸師放回手牌。",
                "【进化时】将对方场上的1张驯兽师放回到其手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When an effect adds cards to your opponent's hand, you may play 1 [Thomas H. Norstein] from your hand without paying the cost.",
                "【お互いのターン】[ターンに1回]効果で相手の手札が増えたとき、自分の手札から、「トーマ・H・ノルシュタイン」1枚をコストを支払わずに登場できる。",
                "【雙方回合】［每回合1次］對方因效果而增加手牌時，從我方手牌中，1張「托馬・H・諾史丁」不需耗費消耗值即可登場。",
                "【双方的回合】[每回合1次]当对方的手牌因效果而增加时，可以从我方的手牌中不支付费用登场1张“托马・H・诺尔修坦”。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_return_tamer(ctx),
            },
        ),
        Effect::new(
            When::OpponentCardAddedToHand,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| opp_hand_grew_play_thomas(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE5: CardDef = CardDef {
        number: "T-B5",
        name: "Base5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OT",
        name: "OppTamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static THOMAS: CardDef = CardDef {
        number: "T-THO",
        name: "トーマ・H・ノルシュタイン",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A p1 Digimon whose [On Play] draws 2 (grows p1's own hand) → OpponentCardAddedToHand on p0.
    static GROWER: CardDef = CardDef {
        number: "T-GROW",
        name: "Growmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 2,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 100;
        g
    }

    #[test]
    fn has_printed_evade() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["BT13-031"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Evade),
            "printed ＜Evade＞"
        );
    }

    // [When Digivolving]: return 1 opponent Tamer to hand.
    #[test]
    fn digivolving_returns_opp_tamer() {
        let reg = Registry::new(vec![&CARD, &BASE5, &OPP_TAMER]);
        let mut g = game();
        g.players[0].hand = vec!["BT13-031".into()];
        g.players[0].battle.push(inst(1, &["T-B5"]));
        g.players[0].deck = vec!["T-B5".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OT"])); // an opponent Tamer
        let mut e = Engine::new(g, &reg);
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
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(options.contains(&10), "opponent Tamer is a target");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "opp Tamer returned to hand"
        );
    }

    // [All Turns][OPT]: an effect grows the opponent's hand → play Thomas from hand free.
    #[test]
    fn opp_hand_grows_plays_thomas() {
        let reg = Registry::new(vec![&CARD, &BASE5, &GROWER, &THOMAS]);
        let mut g = game();
        g.turn = 1; // opponent's turn
        // MirageGaogamon carrying the box must be the TOP of its stack for its [All Turns] reactor
        // to be live (its under-card sits beneath it).
        g.players[0].battle.push(inst(1, &["T-B5", "BT13-031"]));
        g.players[0].hand = vec!["T-THO".into()];
        g.players[1].hand = vec!["T-GROW".into()];
        g.players[1].deck = vec!["T-B5".into(); 5];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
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
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-THO")),
            "played Thomas for free when the opponent's hand grew"
        );
    }
}
