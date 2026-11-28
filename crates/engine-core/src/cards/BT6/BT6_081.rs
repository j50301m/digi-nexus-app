//! BT6-081 Titamon（タイタモン） — Purple Digimon, Lv.6, DP 12000, play cost 12, Mega, [Shaman], Virus.
//! Digivolve: Purple Lv.5: Cost 4.
//! Effect: [When Digivolving] Trash 1 card in your hand. Then, you may play 1 purple level 4 or
//!         lower Digimon card from your trash without paying its memory cost.
//!         [Your Turn][Once Per Turn] When you trash a card in your hand using one of your effects,
//!         this Digimon gets +2000 DP and ＜Security Attack +1＞ for the turn. (This Digimon checks
//!         1 additional security card.)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

fn cheap_purple_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&Color::Purple)
        && d.printed_level().matches(|l| l <= 4)
}

use crate::decision::prompt::catalog::bt6_081::TRASH_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    // "Trash 1 card in your hand" — a mandatory trash (the player picks which); skipped only when
    // the hand is empty (nothing to trash). This is not gated on the later "you may play".
    if !ctx.game.own_hand().is_empty() {
        let trash_idx = ctx.pick_cards_prompt(p, CardZone::Hand, 1, 1, &TRASH_PICK)?;
        ops.push(Op::TrashFromHand {
            player: p,
            indices: trash_idx,
        });
    }
    if ops.is_empty() {
        play_from_actual_trash(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            play_from_actual_trash(ctx)
        }))
    }
}

fn play_from_actual_trash(ctx: &Ctx) -> RunResult {
    play_one_card_from_zones_step(ctx, &[Zone::Trash], cheap_purple_digimon)
}

fn on_hand_trashed(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn] only
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::ModifyDp {
            iid: me.clone(),
            delta: 2000,
            duration: Duration::ThisTurn,
        },
        Op::GrantKeyword {
            targets: vec![me],
            keyword: Kw::SecurityAttack(1),
            duration: Duration::ThisTurn,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-081",
    name: "タイタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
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
                "[When Digivolving] Trash 1 card in your hand. Then, you may play 1 purple level 4 or lower Digimon card from your trash without paying its memory cost.",
                "【進化時】自分の手札を1枚破棄する。その後、自分のトラッシュから、紫のLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【進化時】廢除我方手牌1張。之後，從我方廢卡區中，1張紫色Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【进化时】丢弃我方的1张手牌。此后，可以从我方的废弃区中，不支付费用登场1张等级不高于Lv.4的紫色数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When you trash a card in your hand using one of your effects, this Digimon gets +2000 DP and ＜Security Attack +1＞ for the turn. (This Digimon checks 1 additional security card.)",
                "【自分のターン】［ターンに1回］自分の効果で自分の手札を破棄したとき、このターンの間、このデジモンのDPを+2000し、このデジモンは≪セキュリティアタック+1≫（このデジモンがチェックするセキュリティの枚数+1）を得る。",
                "【我方回合】［每回合1次］因我方的效果而廢除我方手牌時，在這個回合，此數碼寶貝的DP值+2000，並獲得《安全區攻擊+1》（此數碼寶貝進行確認安全區的張數+1）。",
                "【我方的回合】[每回合1次]当因我方的效果丢弃我方的手牌时，本回合中，此数码宝贝的DP+2000，并获得《安防攻击+1》（此数码宝贝判定安防卡牌的张数+1）效果。",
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
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::HandTrashedByEffect,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_hand_trashed(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE5: CardDef = CardDef {
        number: "T-BASE5",
        name: "Base5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static CHEAP: CardDef = CardDef {
        number: "T-CHEAP",
        name: "Cheapmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-F",
        name: "Fillmon",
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

    // [When Digivolving]: trash 1 hand card (mandatory) → that hand-trash FEEDS the [Your Turn]
    // reactor (+2000 DP & ＜Security Attack +1＞), which waits until the optional play finishes.
    #[test]
    fn digivolving_trashes_feeds_reactor_then_plays_from_trash() {
        let reg = Registry::new(vec![&CARD, &BASE5, &CHEAP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(stack_of(1, &["T-BASE5"])); // digivolve source
        g.players[0].hand = vec!["BT6-081".into(), "T-F".into()];
        g.players[0].deck = vec!["T-F".into()];
        g.players[0].trash = vec!["T-CHEAP".into()]; // the recur target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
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
                _ => e.answer_choice(Answer::Number(0)), // digivolve line pick
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // Titamon (iid 1) got the reactor buff for the turn.
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            14000,
            "12000 + 2000 from the reactor"
        );
        assert!(crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)));
        // The Cheapmon was played from the trash for free.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-CHEAP")),
            "purple Lv.4 played from trash"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-F"),
            "the hand card was trashed"
        );
    }
    #[test]
    fn just_trashed_candidate_is_fresh_and_reactor_waits_through_decline() {
        for accept in [true, false] {
            let reg = Registry::new(vec![&CARD, &BASE5, &CHEAP, &FILLER]);
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 6;
            g.memory = 6;
            g.next_iid = 50;
            g.players[0].battle.push(stack_of(1, &[BASE5.number]));
            g.players[0].hand = vec![CARD.number.into(), CHEAP.number.into()];
            g.players[0].deck = vec![FILLER.number.into()];
            let mut e = Engine::new(g, &reg);
            let mut result = e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            });
            let mut saw_play = false;
            for _ in 0..12 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().unwrap().clone();
                result = match d.kind.selection_kind().clone() {
                    DecisionKind::ChooseCards {
                        options, min: 1, ..
                    } => {
                        let index = options.iter().position(|c| c == CHEAP.number).unwrap();
                        e.answer_choice(Answer::Indices(vec![index]))
                    }
                    DecisionKind::ChooseCards {
                        min: 0, options, ..
                    } => {
                        saw_play = true;
                        assert!(e.game().players[0].trash.iter().any(|c| c == CHEAP.number));
                        assert!(!e.game().players[0].hand.iter().any(|c| c == CHEAP.number));
                        assert_eq!(
                            crate::effective_dp(e.game(), &reg, 1),
                            12000,
                            "reactor waits for the whole box"
                        );
                        let index = options.iter().position(|c| c == CHEAP.number).unwrap();
                        e.answer_choice(Answer::Indices(if accept { vec![index] } else { vec![] }))
                    }
                    DecisionKind::ChooseMode { .. }
                        if d.prompt.intent == PickIntent::DigivolveCost =>
                    {
                        e.answer_choice(Answer::Number(0))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    other => panic!("unexpected decision: {other:?}"),
                };
            }
            assert_eq!(result, StepResult::Idle);
            assert!(saw_play);
            assert_eq!(
                e.committed().players[0]
                    .battle
                    .iter()
                    .filter(|i| i.stack_top().map(String::as_str) == Some(CHEAP.number))
                    .count(),
                usize::from(accept)
            );
            assert_eq!(
                e.committed().players[0]
                    .trash
                    .iter()
                    .any(|c| c == CHEAP.number),
                !accept
            );
            assert_eq!(crate::effective_dp(e.committed(), &reg, 1), 14000);
        }
    }
}
