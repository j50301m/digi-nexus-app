//! BT23-054 Magnamon（マグナモン） — Digimon / Black·Blue / Lv.4 / DP 7000 / play 7 / Armor Form / Free /
//!   [Holy Warrior]/[Royal Knight]/[CS].
//! Digivolve: Black·Blue Lv.3: Cost 4. [Special Digivolution Condition] [Digivolve] [Veemon]/Lv.3
//!   w/[CS] trait: Cost 3.
//! [Effect]
//!   ＜Blocker＞ ＜Armor Purge＞
//!   [On Play] [When Digivolving] ＜Draw 1＞. Then, 1 of your Digimon with the [Royal Knight] or
//!     [CS] trait can't be returned to hands or decks by your opponent's effects until their turn
//!     ends.
//! [Inherited] (none)
//! [Security] (none)
//! (no official Q&A)
//!
//! References: §4-24.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_054::PROTECT_PICK;

/// "1 of your Digimon with the [Royal Knight] or [CS] trait" — exact trait match on either.
fn protectable(d: &FieldCard<'_>) -> bool {
    d.is_digimon()
        && (crate::card_query::catalog::bt23_054::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt23_054::TRAIT_EXACT_2.matches(&d))
}

/// `[On Play]`/`[When Digivolving]`: ＜Draw 1＞, then grant 1 of your [Royal Knight]/[CS] Digimon
/// the opponent-scoped return immunity until their turn ends.
fn draw_then_protect(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }],
        |ctx, _| protect(ctx),
    ))
}

fn protect(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    let targets: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| protectable(&d)))
        .collect();
    // "Then, 1 of your … can't be returned" — mandatory when a candidate exists (no gate).
    if !targets.is_empty()
        && let Some(t) = ctx
            .pick_from_iids_prompt(targets, 1, 1, &PROTECT_PICK)?
            .first()
            .cloned()
    {
        ops.push(Op::GrantImmunity {
            targets: vec![t],
            immunity: Immunity::ReturnByOpponentEffects,
            duration: until_their_turn_end(ctx),
        });
    }
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-054",
    name: "マグナモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Blue],
    attribute: Attribute::Free,
    form: Form::Armor,
    level: CardNumber::new(4),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // Dual colour = two single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Veemon] (bare bracket = exact name): Cost 3.
        DigivolveReq {
            name_exact: Some("ブイモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[CS] trait: Cost 3.
        DigivolveReq {
            level: Some(3),
            cost: 3,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
        crate::TypeTrait::CS,
    ],
    properties: &[Property::Blocker, Property::ArmorPurge],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] ＜Draw 1＞. Then, 1 of your Digimon with the [Royal Knight] or [CS] trait can't be returned to hands or decks by your opponent's effects until their turn ends.",
            "【登場時】【進化時】≪1ドロー≫。その後、相手のターン終了まで、特徴に「ロイヤルナイツ」/「CS」を持つ自分のデジモン1体は相手の効果で手札/デッキに戻らない。",
            "【登場時】【進化時】《1抽》。之後，在對方回合結束前，我方1隻擁有「皇家騎士」/「CS」特徵的數碼寶貝不會因對方的效果而放回手牌/卡組。",
            "【登场时】【进化时】《抽1张卡》。此后，直到对方的回合结束为止，我方1只拥有“皇家骑士”/“CS”特征的数码宝贝不会因对方的效果而放回到手牌/卡组。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| draw_then_protect(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| draw_then_protect(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Royal Knight] Digimon (the protect target).
    static RK: CardDef = CardDef {
        number: "T-RK",
        name: "Rkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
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
    // An opponent Main driver that returns the fixed iid 1 to the hand (an opponent-effect bounce).
    static RET1: CardDef = CardDef {
        number: "T-RET1",
        name: "Retmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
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
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ReturnToHand {
                            iid: ctx.game.test_reference(1),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digivolve_lines_and_printed_keywords() {
        // §4-24: no multi-colour AND line; the special lines are the Veemon name + the CS trait.
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ブイモン") && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["CS"] && r.level == Some(3) && r.cost == 3)
        );
        assert!(CARD.properties.contains(&Property::Blocker));
        assert!(CARD.properties.contains(&Property::ArmorPurge));
    }

    // [On Play]: draws 1, grants the N7 return immunity to the picked [Royal Knight] Digimon, and
    // the opponent's bounce is then actually blocked (opponent-scope enforcement end to end).
    #[test]
    fn on_play_draws_protects_and_blocks_opponent_bounce() {
        let reg = Registry::new(vec![&CARD, &RK, &FILLER, &RET1]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-RK"]));
        g.players[0].hand = vec!["BT23-054".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if e.decision().unwrap().prompt.label.as_ref() == Some(&PROTECT_PICK) {
                assert_eq!(e.game().players[0].hand, vec!["T-FILL".to_string()]);
                assert_eq!(e.game().players[0].deck.len(), 1);
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&1),
                        "the [Royal Knight] Digimon is a candidate"
                    );
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 1, "＜Draw 1＞ fired");
        assert_eq!(c.players[0].hand.len(), 1, "the drawn card is in the hand");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i
                    .buffs()
                    .iter()
                    .any(|b| b.kind == BuffKind::Immune(Immunity::ReturnByOpponentEffects))),
            "the picked Digimon carries the N7 opponent-scoped return immunity"
        );
        // The opponent's effect now tries to bounce it on THEIR turn — blocked by the immunity.
        let mut g2 = c.clone();
        g2.turn = 1;
        // p0-view memory axis: p1 acting needs a negative value or the turn flips after the
        // action and p0's draw makes the hand count read as a phantom "bounce".
        g2.memory = -5;
        g2.next_iid = 90;
        g2.players[1].battle.push(inst(30, &["T-RET1"]));
        let hand_before = g2.players[0].hand.len();
        let mut e2 = Engine::new(g2, &reg);
        let mut r2 = e2.act(Action::ActivateMain { iid: 30 });
        let mut guard2 = 0;
        while r2 == StepResult::AwaitDecision && guard2 < 10 {
            guard2 += 1;
            r2 = e2.answer_choice(Answer::Bool(true));
        }
        let c2 = e2.committed();
        assert!(
            c2.players[0].battle.iter().any(|i| i.iid == 1),
            "the protected Digimon was NOT returned by the opponent's effect"
        );
        assert_eq!(
            c2.players[0].hand.len(),
            hand_before,
            "no bounce into the hand"
        );
    }

    // [When Digivolving]: the identical draw+protect body, driven via Action::Digivolve.
    #[test]
    fn when_digivolving_draws_and_protects() {
        static SRC3: CardDef = CardDef {
            number: "T-SRC3",
            name: "Src3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC3, &RK, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SRC3"]));
        g.players[0].hand = vec!["BT23-054".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // §8-1-3 digivolve draw + the box draw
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i
                    .buffs()
                    .iter()
                    .any(|b| b.kind == BuffKind::Immune(Immunity::ReturnByOpponentEffects))),
            "digivolving granted the N7 opponent-scoped return immunity"
        );
    }

    // With no OTHER candidate the just-played Magnamon (itself [Royal Knight]) is the only pick.
    #[test]
    fn on_play_can_protect_itself() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT23-054".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            // Magnamon itself IS a [Royal Knight] Digimon once played, so the pick offers it.
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![50], "only the just-played Magnamon qualifies");
                    e.answer_choice(Answer::Iids(vec![50]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 0, "＜Draw 1＞ fired");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 50)
                .is_some_and(|i| i
                    .buffs()
                    .iter()
                    .any(|b| b.kind == BuffKind::Immune(Immunity::ReturnByOpponentEffects))),
            "Magnamon may protect itself"
        );
    }
}
