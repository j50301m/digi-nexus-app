//! BT5-094 Rowdy Rocker（ラウディロッカー） — Red Option, play cost 2.
//! Effect: [Main] You may place 1 red level 4 or lower Digimon card from your hand under 1 of your
//!           Digimon as its bottom digivolution card. If you do, trigger ＜Draw 2＞.
//! Inherited: (none)
//! Security: [Security] Add this card to its owner's hand.
//!
//! - effect[0] `[Main]` (M10): a single optional "you may [place] 1" — labeled yes/no gate, then the
//!   hand-card pick + the host pick. Places the chosen red Lv.4-or-lower Digimon from hand UNDER a
//!   chosen friendly Digimon at the BOTTOM of its stack (`Op::PlaceHandCardUnderAsDigivolution { bottom:
//!   true }` — the M10 bottom flag, §4-4-2). "If you do" → then ＜Draw 2＞ (`Op::Draw { n: 2 }`).
//! - effect[1] `[Security]`: add this card to its owner's hand (`Op::ReturnThisSecurityCard`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_094::HAND_PICK;
use crate::decision::prompt::catalog::bt5_094::HOST_PICK;
use crate::decision::prompt::catalog::bt5_094::PLACE_GATE;

fn red_lv4_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.is_level_at_most(4)
        && d.printed_colors().contains(&Color::Red)
}

fn main_effect(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // Candidate hand cards (red Lv.4 Digimon) and hosts (your Digimon).
    let hand_cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(red_lv4_digimon))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    let hosts = ctx.all_digimons(Filter::your_digimon());
    if hand_cands.is_empty() || hosts.is_empty() {
        return Ok(Outcome::Nothing); // can't place → the whole "you may" does nothing
    }
    ctx.activate_selection(&PLACE_GATE, |ctx| {
        let opts: Vec<CardId> = hand_cands.iter().map(|(_, c)| c.clone()).collect();
        let Some((selected, host)) = ctx.choose_cards_and_host(
            opts,
            vec![CardZone::Hand; hand_cands.len()],
            (1, 1),
            &hosts,
            false,
            &HAND_PICK,
            &HOST_PICK,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        let Some((hand_index, _)) = selected
            .first()
            .and_then(|&pick| hand_cands.get(pick))
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::then_sequence(
            vec![Op::PlaceHandCardUnderAsDigivolution {
                host,
                hand_index,
                bottom: true,
            }],
            move |_ctx, applied| {
                Ok(if applied.took_effect(0) {
                    Outcome::Sequence(vec![Op::Draw { player: p, n: 2 }])
                } else {
                    Outcome::Nothing
                })
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT5-094",
    name: "ラウディロッカー",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(2),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-hand",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Add this card to its owner's hand.",
                "【セキュリティ】このカードを手札に加える。",
                "【安全區】將這張卡片加入手牌。",
                "【安防】此卡牌加入手牌。",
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
                "[Main] You may place 1 red level 4 or lower Digimon card from your hand under 1 of your Digimon as its bottom digivolution card. If you do, trigger ＜Draw 2＞. (Draw 2 cards from your deck.)",
                "【メイン】自分の手札から、赤のLv.4以下のデジモンカード1枚を自分のデジモン1体の進化元の1番下に置ける。そうしたとき、≪2ドロー≫（自分のデッキからカードを2枚引く）。",
                "【主要】從我方手牌中，將1張紅色Lv.4以下的數碼寶貝卡放在我方1隻數碼寶貝的進化元最下方。同時，《2抽》（從我方的卡組中抽取2張卡片）。",
                "【主要】可以从我方的手牌中，将1张等级不高于Lv.4的红色数码宝贝卡牌置于我方1只数码宝贝的进化源最下方。那样做时，《抽2张卡》（从我方的卡组上方抽取2张卡牌）。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_effect(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED4: CardDef = CardDef {
        number: "T-R4",
        name: "Red4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // box1: place a red Lv.4 from hand under a Digimon at the BOTTOM, then draw 2.
    #[test]
    fn main_places_at_bottom_and_draws_two() {
        let reg = Registry::new(vec![&CARD, &RED4, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 2;
        // Host already has a base under it; the placement must go BELOW that (index 0).
        g.players[0].battle.push(stack_of(1, &["T-R4", "T-HST"])); // [base, top]
        g.players[0].hand = vec!["BT5-094".into(), "T-R4".into()];
        g.players[0].deck = vec![RED4.number.into(), HOST.number.into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let decision = e.decision().expect("source and host together").clone();
        assert!(matches!(decision.kind, DecisionKind::Optional { .. }));
        assert!(matches!(
            decision.kind.selection_kind(),
            DecisionKind::ChooseGrouped { .. }
        ));
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision,
            "a source without a host is incomplete"
        );
        assert_eq!(e.decision().expect("still pending").kind, decision.kind);
        e = Engine::restore(e.snapshot(), &reg);
        let mut selections = 0;
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped {
                    groups, locations, ..
                } => {
                    let source = *groups[0].eligible.first().expect("source");
                    let host = groups[1]
                        .eligible
                        .iter()
                        .copied()
                        .find(|&index| {
                            locations
                                .get(index)
                                .and_then(Option::as_ref)
                                .is_some_and(|location| location.iid == 1)
                        })
                        .expect("intended host");
                    selections += 1;
                    e.answer_choice(Answer::Indices(vec![source, host]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the red Lv.4 (hand)
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])), // host
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(selections, 1, "one optional placement decision");
        let c = e.committed();
        let host = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            host.stack(),
            vec!["T-R4".to_string(), "T-R4".to_string(), "T-HST".to_string()],
            "the hand card landed at the BOTTOM (index 0)"
        );
        assert_eq!(
            c.players[0].deck.len(),
            0,
            "＜Draw 2＞ drew both deck cards"
        );
    }

    // box #1 [Security]: a checked Option card is added to its owner's hand (not trashed).
    #[test]
    fn security_adds_to_hand() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 20;
        g.players[0].battle.push(stack_of(1, &["T-HST"]));
        g.players[1].security = vec!["BT5-094".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(c.players[1].hand.iter().any(|x| x == "BT5-094"));
        assert!(!c.players[1].trash.iter().any(|x| x == "BT5-094"));
    }
}
