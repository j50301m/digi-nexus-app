//! BT11-089 Akiho Rindou（鈴童アキホ） — Red Tamer, play cost 3.
//! Effect:
//!   [On Play] Reveal the top 4 cards of your deck. Add 1 red Digimon card with [Vaccine] in its
//!     traits among them to your hand. Place the rest at the bottom of your deck in any order.
//!   [Your Turn] When you play a red Digimon with [Avian], [Bird], [Beast], [Animal], or [Sovereign],
//!     other than [Sea Animal], in one of its traits by an effect, by suspending this Tamer, that
//!     Digimon gains ＜Rush＞ for the turn.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! - effect[2] `[Security]`: play this Tamer for free.
//!
//! References: Q2115, §15-7, §7-1.

use crate::card_query::catalog::bt11_089 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_089::ADD_PROMPT;
use crate::decision::prompt::catalog::bt11_089::RUSH_GATE;

/// "red Digimon card with [Vaccine] in its traits" — the reveal-add predicate. In DCG the printed
/// Vaccine/Virus/Data line is the card's ATTRIBUTE (the `Attribute` field), which "[Vaccine] in its
/// traits" references (a real red Vaccine Digimon — e.g. BT11-007 Biyomon — lists [Bird] in its
/// digi_types and Vaccine only as its attribute). A `rule_trait`-granted "[Vaccine]" also counts.
fn red_vaccine_digimon(r: &RevealedCard) -> bool {
    r.is_digimon_card() && r.has_color(Color::Red) && r.matches_trait(&query::TRAIT_EXACT_1)
}

/// Q2115: 「特徴に「鳥」か「獣」を含む赤のデジモン」 — a substring of the Japanese trait, so 巨鳥型
/// and 聖獣型 count while 水棲哺乳類型 (the English face's [Sea Animal]) does not.
fn red_qualifying_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon()
        && d.printed_colors().contains(&Color::Red)
        && (d.matches_trait(&query::TRAIT_CONTAINS_AVIAN_BIRD)
            || d.matches_trait(&query::TRAIT_CONTAINS_BEAST_ANIMAL_SOVEREIGN))
}

fn on_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        4,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let hand_offset =
                pick_one_revealed_where(ctx, &revealed, red_vaccine_digimon, &ADD_PROMPT)?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(hand_offset.into_iter().collect())],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

fn when_played_by_effect_trigger(ctx: &Ctx) -> bool {
    ctx.event.effect_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let CardPlayFacts { iid, player, .. } = play.receipt();
        // "when YOU play a red qualifying Digimon by an effect".
        if *player != ctx.controller {
            return false;
        }
        if !top_card_def(ctx.game, ctx.registry, iid.clone())
            .is_some_and(|d| red_qualifying_digimon(&d))
        {
            return false;
        }
        true
    })
}

const WHEN_PLAYED_BY_EFFECT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2 cost = suspend THIS Tamer: unavailable if already suspended / can't suspend / declined.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) || false {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&RUSH_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let targets: Vec<Iid> = ctx
                .event
                .effect_plays()
                .filter(|play| {
                    play.player == ctx.controller
                        && play.facts.as_ref().is_some_and(|facts| {
                            facts.colors.contains(&Color::Red)
                                && (facts.matches_trait(&query::TRAIT_CONTAINS_AVIAN_BIRD)
                                    || facts.matches_trait(
                                        &query::TRAIT_CONTAINS_BEAST_ANIMAL_SOVEREIGN,
                                    ))
                        })
                })
                .map(|play| play.iid.clone())
                .collect();

            Ok(Outcome::Sequence(vec![Op::GrantKeyword {
                targets,
                keyword: Kw::Rush,
                duration: Duration::ThisTurn,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT11-089",
    name: "鈴童アキホ",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying its memory cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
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
                "[On Play] Reveal the top 4 cards of your deck. Add 1 red Digimon card with [Vaccine] in its traits among them to your hand. Place the rest at the bottom of your deck in any order.",
                "【登場時】自分のデッキの上から4枚オープンする。その中の特徴に「ワクチン種」を持つ赤のデジモンカード1枚を手札に加える。残りは好きな順番でデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開4張卡片。將其中1張擁有「疫苗種」特徵的紅色數碼寶貝卡加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【登场时】翻开我方卡组最上方的4张卡牌。将其中1张拥有“疫苗种”特征的红色数码宝贝卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When you play a red Digimon with [Avian], [Bird], [Beast], [Animal], or [Sovereign], other than [Sea Animal], in one of its traits by an effect, by suspending this Tamer, that Digimon gains ＜Rush＞ for the turn.",
                "【自分のターン】効果で特徴に「鳥」か「獣」を含む赤の自分のデジモンが登場したとき、このテイマーをレストさせることで、このターンの間、そのデジモンは≪速攻≫を得る。",
                "【我方回合】我方擁有「鳥」或「獸」特徵的紅色數碼寶貝因效果而登場時，使此馴獸師休息，在這個回合，該數碼寶貝獲得《速攻》。",
                "【我方的回合】当我方特征中包含“鸟”或“兽”的红色数码宝贝通过效果登场时，可将此驯兽师转换为休息状态，本回合中，该数码宝贝获得《速攻》效果。",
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
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::staged(
            When::WhenPlayedByEffect,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(when_played_by_effect_trigger)),
                stages: &WHEN_PLAYED_BY_EFFECT_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED_VAC: CardDef = CardDef {
        number: "T-RV",
        name: "バードラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        // A real red Vaccine Digimon: Vaccine is its ATTRIBUTE (the printed line "[Vaccine] in its
        // traits" references), [Giant Bird] is a trait (carries the "Bird" substring for the ＜Rush＞ box).
        attribute: Attribute::Vaccine,
        traits: &[crate::TypeTrait::GIANT_BIRD],
        ..CardDef::EMPTY
    };
    // A red Digimon whose ONLY qualifying-looking trait is [Sea Animal] (contains "Animal" but is
    // explicitly excluded by Q2115) — must NOT get ＜Rush＞.
    static SEA_ANIMAL: CardDef = CardDef {
        number: "T-SA",
        name: "シードラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::SEA_ANIMAL],
        ..CardDef::EMPTY
    };
    // A red [Beast]-trait Digimon (the effect-play target that SHOULD gain ＜Rush＞).
    static RED_BEAST: CardDef = CardDef {
        number: "T-RB",
        name: "レオモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::BEAST],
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
    // A [Main] Digimon that plays a fixed trash card by EFFECT (drives WhenPlayedByEffect).
    static PLAYER_BY_EFFECT: CardDef = CardDef {
        number: "T-PBE",
        name: "Playermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                // play the top trash card for free (effect-driven play → PlayedByEffect).
                run: |ctx| {
                    if ctx.game.trash(ctx.controller).is_empty() {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlayCardFromZone {
                            player: ctx.controller,
                            zone: Zone::Trash,
                            index: 0,
                            payment: Payment::WithoutPaying,
                            trigger_on_play: true,
                            then_grant: None,
                            enters_suspended: false,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g
    }

    // [On Play]: reveal 4, add the sole red [Vaccine] Digimon to hand; the rest go to the deck bottom.
    #[test]
    fn on_play_adds_red_vaccine_digimon_to_hand() {
        let reg = Registry::new(vec![&CARD, &RED_VAC, &FILLER]);
        let mut g = game();
        g.players[0].hand = vec!["BT11-089".into()];
        // tail = top: revealed 4 = RV(o0), FILL, FILL, FILL.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-RV".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseCards { options, .. } => {
                    let i = options
                        .iter()
                        .position(|c| c == "T-RV")
                        .expect("RV present");
                    e.answer_choice(Answer::Indices(vec![i]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-RV".to_string()),
            "red [Vaccine] Digimon added to hand"
        );
        assert!(
            !c.players[0].deck.iter().any(|x| x == "T-RV"),
            "it left the deck"
        );
    }

    // [Your Turn] when you play a red [Beast] Digimon BY AN EFFECT, by suspending this Tamer it gains
    // ＜Rush＞ for the turn.
    #[test]
    fn effect_play_of_red_beast_grants_rush() {
        let reg = Registry::new(vec![&CARD, &RED_BEAST, &PLAYER_BY_EFFECT]);
        let mut g = game();
        g.players[0].battle.push(on_field(1, "BT11-089")); // Akiho (the reactor)
        g.players[0].battle.push(on_field(2, "T-PBE")); // the effect-player
        g.players[0].trash = vec!["T-RB".into()]; // trash = red Beast to play by effect
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // suspend to grant ＜Rush＞
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let beast = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-RB"))
            .expect("red Beast played");
        assert!(
            crate::has_keyword(c, &reg, beast.iid, Property::Rush),
            "gained ＜Rush＞"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Akiho suspended (the cost)"
        );
    }

    // Q2115: a [Sea Animal]-trait Digimon (contains "Animal" but is the explicit exception) does NOT
    // qualify — no ＜Rush＞, no suspend (the window never opens).
    #[test]
    fn sea_animal_excluded() {
        let reg = Registry::new(vec![&CARD, &SEA_ANIMAL, &PLAYER_BY_EFFECT]);
        let mut g = game();
        g.players[0].battle.push(on_field(1, "BT11-089"));
        g.players[0].battle.push(on_field(2, "T-PBE"));
        g.players[0].trash = vec!["T-SA".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // any yes/no would be the (never-offered) gate
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let sa = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-SA"))
            .expect("Sea Animal played");
        assert!(
            !crate::has_keyword(c, &reg, sa.iid, Property::Rush),
            "[Sea Animal] excluded → no ＜Rush＞"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Akiho not suspended (window never opened)"
        );
    }

    #[test]
    fn security_plays_akiho_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = game();
        g.turn = 1;
        g.memory = 0;
        g.players[1].battle.push(on_field(1, "T-FILL"));
        g.players[0].security = vec!["BT11-089".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT11-089")),
            "Akiho played from security for free"
        );
    }
}
