//! BT22-073 Crescemon（クレシェモン） — Digimon / Purple·Blue / Lv.5 / DP 7000 / play 7 / Ultimate / Data /
//!   [Wizard]/[Night Claw]/[CS].
//! Digivolve: Purple/Blue Lv.4: Cost 4 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.4 w/[Night Claw]/[Light Fang]/[CS] trait: Cost 3.
//! [Effect]
//!   ＜Jamming＞
//!   [When Digivolving] ＜Draw 1＞ and trash 1 card in your hand. Then, if this Digimon's stack has 2 or
//!     more same-level cards, 1 of your opponent's Digimon or Tamers can't suspend until their turn
//!     ends.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When this Digimon with the [Night Claw], [Light Fang] or [Galaxy]
//!     trait would be deleted, by trashing 2 same-level cards from its digivolution cards, it isn't
//!     deleted.
//! [Security] (none)
//! Q&A: Q4932 — "2 or more same-level cards" = 2+ cards sharing a level among ALL stacked cards (top
//!   included).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_073::LEVEL_PICK;
use crate::decision::prompt::catalog::bt22_073::PAIR_PICK;
use crate::decision::prompt::catalog::bt22_073::PREVENT_GATE;
use crate::decision::prompt::catalog::bt22_073::RESTRICT_PICK;

/// Whether `iid`'s stack has 2+ cards sharing a level among ALL stacked cards (top included, Q4932).
fn stack_has_two_same_level(ctx: &Ctx, iid: Iid) -> bool {
    stack_has_same_level_pair(ctx.game, ctx.registry, iid)
}

/// The opponent's battle-area "Digimon or Tamer" instances (the OR target set).
fn opponent_digimon_or_tamer(ctx: &Ctx) -> Vec<Iid> {
    let opp = 1 - ctx.controller;
    {
        ctx.game
            .battle(opp)
            .filter(|i| {
                top_card_def(ctx.game, ctx.registry, i.iid())
                    .is_some_and(|d| d.is_digimon() || d.is_tamer())
            })
            .map(|i| i.iid())
            .collect()
    }
}

/// `[When Digivolving]`: ＜Draw 1＞ + trash 1 hand card, then (if ≥2 same-level) restrict 1 opponent
/// Digimon/Tamer from suspending until their turn ends.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "＜Draw 1＞ and trash 1 card in your hand." — the draw is step 1, the trash picks from the
    // hand it produced.
    Ok(Outcome::then_sequence(
        vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }],
        move |ctx, _| {
            let ops = trash_one_in_hand(ctx)?;
            if ops.is_empty() {
                restrict_opponent(ctx, me)
            } else {
                Ok(Outcome::then_sequence(ops, move |ctx, _| {
                    restrict_opponent(ctx, me)
                }))
            }
        },
    ))
}

fn restrict_opponent(ctx: &Ctx, me: Iid) -> RunResult {
    if stack_has_two_same_level(ctx, me) {
        let cands = opponent_digimon_or_tamer(ctx);
        if let Some(iid) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &RESTRICT_PICK)?
            .first()
            .cloned()
        {
            return Ok(Outcome::Sequence(vec![Op::Restrict {
                iid,
                restriction: Restriction::Suspend,
                duration: until_their_turn_end(ctx),
            }]));
        }
    }
    Ok(Outcome::Nothing)
}

/// Inherited `[All Turns][OPT]` survive-by-trashing (any deletion cause; carrier has
/// [Night Claw]/[Light Fang]/[Galaxy]).
static INHERITED_WOULD_BE_DELETED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldBeDeleted { iid, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(host) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != host {
            return false;
        }
        let trait_ok = top_card_def(ctx.game, ctx.registry, host).is_some_and(|d| {
            crate::card_query::catalog::bt22_073::TRAIT_EXACT_1.matches(&d)
                || crate::card_query::catalog::bt22_073::TRAIT_EXACT_2.matches(&d)
                || crate::card_query::catalog::bt22_073::TRAIT_EXACT_3.matches(&d)
        });
        if !trait_ok {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::TrashSameLevelPair {
            host: CostPlacementHost::This,
            level_prompt: &LEVEL_PICK,
            pair_prompt: &PAIR_PICK,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT22-073",
    name: "クレシェモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Blue],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Night Claw]/[Light Fang]/[CS]: Cost 3 (OR = 3 lines).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["ナイトクロウ"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["ライトファング"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::WIZARD,
        crate::TypeTrait::NIGHT_CLAW,
        crate::TypeTrait::CS,
    ],
    properties: &[Property::Jamming],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] ＜Draw 1＞ and trash 1 card in your hand. Then, if this Digimon's stack has 2 or more same-level cards, 1 of your opponent's Digimon or Tamers can't suspend until their turn ends.",
                "【進化時】≪1ドロー≫し、自分の手札1枚を破棄する。その後、このデジモンにLv.の同じカードが2枚以上重ねられているなら、相手のターン終了まで、相手のデジモン/テイマー1体はレストできない。",
                "【進化時】《1抽》、廢除我方手牌1張。之後，若疊放在此數碼寶貝、相同Lv.的卡片有2張以上，在對方回合結束前，對方1隻數碼寶貝/馴獸師無法休息。",
                "【进化时】《抽1张卡》，并丢弃我方的1张手牌。此后，若此数码宝贝中重叠有2张或更多Lv.数值相同的卡牌，则直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon with the [Night Claw], [Light Fang] or [Galaxy] trait would be deleted, by trashing 2 same-level cards from its digivolution cards, it isn't deleted.",
                "【お互いのターン】[ターンに1回]特徴に「ナイトクロウ」/「ライトファング」/「銀河型」を持つこのデジモンが消滅するとき、このデジモンの進化元から、Lv.の同じカード2枚を破棄することで、消滅しない。",
                "【雙方回合】［每回合1次］擁有「夜之鴉」/「光之牙」/「銀河型」特徵的此數碼寶貝即將消滅時，從此數碼寶貝的進化元中，廢除2張相同Lv.的卡片，即不會消滅。",
                "【双方的回合】[每回合1次]当拥有“夜之爪”/“光之牙”/“银河型”特征的此数码宝贝将要被消灭时，可从此数码宝贝的进化源中，丢弃2张Lv.数值相同的卡牌，并使此数码宝贝不会被消灭。",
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
        Effect::staged(
            When::WouldBeDeleted,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_WOULD_BE_DELETED_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static NC4: CardDef = CardDef {
        number: "T-NC4",
        name: "NC4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::NIGHT_CLAW],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_jamming() {
        assert!(CARD.properties.contains(&Property::Jamming));
    }

    // [When Digivolving]: draw 1 + trash 1; with 2 same-level (Lv.4) cards, restrict an opponent.
    #[test]
    fn digivolving_draws_trashes_and_restricts() {
        let reg = Registry::new(vec![&CARD, &NC4, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        // Source with a Lv.4 under-card so the result stack has two Lv.4s (NC4 base + BT22-073 is Lv.5;
        // add a second Lv.4 under so ≥2 same-level holds).
        g.players[0].battle.push(inst(1, &["T-NC4", "T-NC4"])); // two Lv.4 under-cards
        g.players[0].hand = vec!["BT22-073".into(), "T-NC4".into()];
        g.players[0].deck = vec!["T-NC4".into(); 3]; // §8-1-3 draw + the ＜Draw 1＞
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // trash pick
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    assert_eq!(e.game().players[0].hand.len(), 2);
                    assert_eq!(e.game().players[0].trash, vec!["T-NC4".to_string()]);
                    assert_eq!(e.game().players[0].deck.len(), 1);
                    e = Engine::restore(e.snapshot(), &reg);
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let restricted = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .is_some_and(|i| {
                i.buffs()
                    .iter()
                    .any(|b| b.kind == BuffKind::Restrict(Restriction::Suspend))
            });
        assert!(restricted, "opponent Digimon restricted from suspending");
    }

    // Inherited [All Turns][OPT] `WouldBeDeleted` (effect index 1): with 2 same-level (Lv.3)
    // digivolution cards, an effect deletion is prevented.
    #[test]
    fn survive_by_trashing_two_same_level() {
        static NC3: CardDef = CardDef {
            number: "T-NC3",
            name: "NC3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            traits: &[crate::TypeTrait::NIGHT_CLAW],
            ..CardDef::EMPTY
        };
        // A Purple Option that deletes 1 opponent Digimon (an effect-driven deletion for the prevent).
        fn del(ctx: &Ctx) -> RunResult {
            let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? else {
                return Ok(crate::OutcomeData::Nothing);
            };
            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                iid: ctx.game.test_reference(t),
            }]))
        }
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deleter",
            card_type: CardType::Option,
            colors: &[Color::Blue], // matches p1's Blue source for §4-22
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| del(ctx),
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &NC4, &NC3, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1's Option is an opponent effect to p0
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3; // memory on p1's side
        g.next_iid = 40;
        // p0's stack: [NC3, NC3, BT22-073, NC4(top)] — two Lv.3 under-cards, carrier has [Night Claw].
        g.players[0]
            .battle
            .push(inst(1, &["T-NC3", "T-NC3", "BT22-073", "T-NC4"]));
        g.players[1].battle.push(inst(20, &["T-NC3"])); // a Blue colour source (§4-22) for the Option
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 1,
                hand_idx: 0,
            },
            &[
                Answer::Iids(vec![1]),
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0, 1])))),
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the deletion was prevented"
        );
    }

    // §15-7-2 / Q2006 + Q2002: the controller also has a BT10-084 Tactimon with NO
    // digivolution cards. On the opponent's turn it may take the trash instead, and a redirect onto a
    // bare stack "still resolves, trashing nothing" (Q2002) — so none of the cards the cost asked for
    // are removed, the "by trashing" condition is unmet, and the leave happens after all.
    #[test]
    fn a_tactimon_redirect_onto_a_bare_stack_leaves_the_cost_unmet() {
        static NC3B: CardDef = CardDef {
            number: "T-NC3",
            name: "NC3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            traits: &[crate::TypeTrait::NIGHT_CLAW],
            ..CardDef::EMPTY
        };
        fn del2(ctx: &Ctx) -> RunResult {
            let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? else {
                return Ok(crate::OutcomeData::Nothing);
            };
            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                iid: ctx.game.test_reference(t),
            }]))
        }
        static DELETER2: CardDef = CardDef {
            number: "T-DEL",
            name: "Deleter",
            card_type: CardType::Option,
            colors: &[Color::Blue],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| del2(ctx),
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &NC4,
            &NC3B,
            &DELETER2,
            &crate::cards::card_bt10_084::CARD,
        ]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["T-NC3", "T-NC3", "BT22-073", "T-NC4"]));
        g.players[0].battle.push(inst(2, &["BT10-084"])); // bare Tactimon
        g.players[1].battle.push(inst(20, &["T-NC3"]));
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 1,
                hand_idx: 0,
            },
            &[
                Answer::Iids(vec![1]),
                Answer::Indices(vec![0, 1]),
                Answer::Indices(vec![0, 1]),
                Answer::Bool(true), // the Tactimon redirect takes the trash — onto nothing
            ],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "§15-7-2: the redirect trashed 0 of 2 ⇒ the cost is unmet ⇒ the deletion happened"
        );
    }
}
