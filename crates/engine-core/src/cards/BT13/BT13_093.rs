//! BT13-093 Omekamon（オメカモン） — Digimon / White / Lv.4 / DP 4000 / play 4 / Champion / Data / Puppet · X Antibody
//! [Effect]
//!   [On Play] ＜Draw 1＞ (Draw 1 card from your deck.)
//!   [On Deletion] Place 1 Digimon card with the [Royal Knight] trait from your hand as the bottom
//!     digivolution card of one of your [King Drasil_7D6] in the breeding area.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q2340.

use crate::card_query::catalog::bt13_093 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_093::HOST_PICK;
use crate::decision::prompt::catalog::bt13_093::PLACE_PICK;

// [On Deletion]: place 1 [Royal Knight] Digimon from hand as the BOTTOM digivolution card of one of
// your [King Drasil_7D6] in the breeding area (mandatory if both exist).
fn on_deletion_place_rk(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // The breeding [King Drasil_7D6] hosts.
    let hosts: Vec<Iid> = ctx
        .game
        .breeding(p)
        .filter(|i| {
            field_top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.matches_name(&query::NAME_EXACT_1))
        })
        .map(|i| i.iid())
        .collect();
    // The [Royal Knight] Digimon cards in hand.
    let rk_hand: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && crate::card_query::catalog::bt13_093::TRAIT_EXACT_1.matches(&d)
            })
        })
        .map(|(i, _)| i)
        .collect();
    if hosts.is_empty() || rk_hand.is_empty() {
        return Ok(Outcome::Nothing); // no host / no eligible card → nothing to place
    }
    // Mandatory pick of the card (forced when only one).
    let opts: Vec<CardId> = rk_hand
        .iter()
        .map(|&i| ctx.game.own_hand()[i].clone())
        .collect();
    let Some(&pos) = ctx.pick_from_cards_prompt(opts, 1, 1, &PLACE_PICK)?.first() else {
        return Ok(Outcome::Nothing);
    };
    let Some(&hand_index) = rk_hand.get(pos) else {
        return Ok(Outcome::Nothing);
    };
    let host = match hosts.as_slice() {
        [only] => only.clone(),
        _ => match ctx
            .pick_from_iids_prompt(hosts, 1, 1, &HOST_PICK)?
            .into_iter()
            .next()
        {
            Some(h) => h,
            None => return Ok(Outcome::Nothing),
        },
    };
    Ok(Outcome::Sequence(vec![
        Op::PlaceHandCardUnderAsDigivolution {
            host,
            hand_index,
            bottom: true,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-093",
    name: "オメカモン",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::PUPPET, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] ＜Draw 1＞ (Draw 1 card from your deck.)",
                "【登場時】≪1ドロー≫（自分のデッキからカードを1枚引く）",
                "【登場時】《1抽》（從我方的卡組中抽取1張卡片）",
                "【登场时】《抽1张卡》（从我方的卡组上方抽取1张卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Place 1 Digimon card with the [Royal Knight] trait from your hand as the bottom digivolution card of one of your [King Drasil_7D6] in the breeding area.",
                "【消滅時】自分の手札から、特徴に「ロイヤルナイツ」を持つデジモンカード1枚を育成エリアの自分の「イグドラシル_7D6」の進化元の下に置く。",
                "【消滅時】從我方手牌中，將1張擁有「皇家騎士」特徵的數碼寶貝卡放置在我方育成區的「世界樹_7D6」的進化元下面。",
                "【消灭时】从我方的手牌中，将1张拥有“皇家骑士”特征的数码宝贝卡牌置于我方养成区中“世界树_7D6”的进化源最下方。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_place_rk(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static KING: CardDef = CardDef {
        number: "T-KING",
        name: "イグドラシル_7D6",
        card_type: CardType::DigiEgg,
        colors: &[Color::White],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static RK: CardDef = CardDef {
        number: "T-RK",
        name: "ナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play] draws 1.
    #[test]
    fn on_play_draws_one() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT13-093".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 1, "drew 1 (played 1, drew 1)");
    }

    // [On Deletion]: place an RK Digimon from hand under a breeding King Drasil (bottom).
    #[test]
    fn on_deletion_places_rk_under_breeding_king() {
        static DEL: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &KING, &RK, &DEL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-093"])); // Omekamon to delete
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        g.players[0].breeding.push(inst(3, &["T-KING"])); // a breeding King Drasil host
        g.players[0].hand = vec!["T-RK".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let king = c.players[0]
            .breeding
            .iter()
            .find(|i| i.iid == 3)
            .expect("king alive");
        assert_eq!(
            king.stack_bottom().map(String::as_str),
            Some("T-RK"),
            "RK placed at the bottom"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-RK"),
            "left the hand"
        );
    }
}
