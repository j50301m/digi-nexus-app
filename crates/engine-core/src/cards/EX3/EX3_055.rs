//! EX3-055 Wormmon（ワームモン） — Purple Digimon, Lv.3, DP 1000, play cost 3, Rookie, [Larva], Free, rarity R.
//! Digivolve: Purple/Red Lv.2, cost 0 (§4-24 dual-colour = TWO single-colour OR lines).
//! Effect (JA; English narrows the name branch incorrectly):
//! 【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「フリー」を持つ紫か赤のカードか
//! 名称に「インペリアルドラモン」を含むカード1枚を手札に加え、1枚を破棄する。
//! 残りは好きな順番でデッキの下に戻す。
//! Inherited: [All Turns] While you have a red Digimon in play, this Digimon gains ＜Retaliation＞.
//!            (When this Digimon is deleted in battle, delete the Digimon it battled.)
//! Security: (none)
//!
//! Q&A references: Q3424.

use crate::card_query::catalog::ex3_055 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex3_055::GROUP_IMPERIALDRAMON_OR_FREE_ADD;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex3_055::GROUP_IMPERIALDRAMON_OR_FREE_TRASH;

use crate::decision::prompt::catalog::ex3_055::ADD_PROMPT;
use crate::decision::prompt::catalog::ex3_055::TRASH_PROMPT;

/// Q3424 (JA): (purple/red AND Free) OR Imperialdramon name.
fn eligible(d: &impl CardTraits) -> bool {
    d.matches_name(&query::NAME_CONTAINS_1)
        || ((d.printed_colors().contains(&Color::Purple)
            || d.printed_colors().contains(&Color::Red))
            && crate::card_query::catalog::ex3_055::TRAIT_EXACT_1.matches(&d))
}

fn on_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        route_revealed,
    ))
}

fn route_revealed(ctx: &Ctx, batch: RevealBatch) -> RunResult {
    let reveal = ctx.revealed(&batch.clone());
    // ONE window: the add and the trash are roles over the same reveal, sharing one
    // eligibility set — "a card can't be both added and trashed" is the window's unconditional
    // cross-role exclusion. Add is role 0, so a lone eligible card is ADDED, never trashed.
    let add_eligible = revealed_offsets_where(&reveal, eligible);
    let trash_eligible = add_eligible.clone();
    let sets = ctx.pick_roles_from_revealed_prompt(
        &reveal,
        vec![
            RevealRoleSpec {
                label: ADD_PROMPT.clone(),
                groups: vec![RevealGroup {
                    label: GroupLabel::Text(GROUP_IMPERIALDRAMON_OR_FREE_ADD.clone()),
                    eligible: add_eligible,
                    min: 1,
                    max: 1,
                }],
            },
            RevealRoleSpec {
                label: TRASH_PROMPT.clone(),
                groups: vec![RevealGroup {
                    label: GroupLabel::Text(GROUP_IMPERIALDRAMON_OR_FREE_TRASH.clone()),
                    eligible: trash_eligible,
                    min: 1,
                    max: 1,
                }],
            },
        ],
        &REVEAL_ROLES_WINDOW,
    )?;
    let mut ops = Vec::new();
    if let Some(offset) = sets.first().and_then(|s| s.first()).copied() {
        ops.push(Op::AddRevealedToHand {
            batch: batch.clone(),
            offsets: vec![offset],
        });
    }
    if let Some(offset) = sets.get(1).and_then(|s| s.first()).copied() {
        ops.push(Op::TrashSelectedRevealed {
            batch: batch.clone(),
            offsets: vec![offset],
        });
    }
    ops.push(Op::ReturnRevealed {
        batch,
        to_top_offsets: vec![],
    });
    Ok(Outcome::Sequence(ops))
}

/// `[All Turns]` inherited: while the controller has a red Digimon in play, the carrier gains
/// ＜Retaliation＞ (§16-13). Each friendly is asked its CURRENT colour (— a
/// treated-as-red Digimon counts; `Filter::color` in-fold deliberately reads printed).
fn retaliation_while_red_condition(pctx: &PersistentCtx) -> bool {
    pctx.game.battle(pctx.controller).any(|i| {
        top_card_def(pctx.game, pctx.registry, i.iid())
            .is_some_and(|d| d.is_digimon() && d.has_color(Color::Red))
    })
}

pub static CARD: CardDef = CardDef {
    number: "EX3-055",
    name: "ワームモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Free,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::LARVA],
    effect_texts: &[EffectText {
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
            "[On Play] Reveal the top 3 cards of your deck. Add 1 purple or red card with [Imperialdramon] in its name or [Free] in its traits among them to your hand, and trash 1 purple or red card with [Imperialdramon] in its name or [Free] in its traits among them. Place the rest at the bottom of your deck in any order.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「フリー」を持つ紫か赤のカードか名称に「インペリアルドラモン」を含むカード1枚を手札に加え、1枚を破棄する。残りは好きな順番でデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「自由種」特徵紫色或紅色的卡片或名稱包含「帝皇龍甲獸」的卡片加入手牌，1張廢除。其餘卡片依任意順序放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“自由”特征的紫色或红色卡牌或名称中包含“帝皇龙甲兽”的卡牌加入手牌，丢弃其中1张拥有“自由”特征的紫色或红色卡牌或名称中包含“帝皇龙甲兽”的卡牌。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: retaliation_while_red_condition,
            grants: &[Modifier::Keyword(Property::Retaliation)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static IMP_PURPLE: CardDef = CardDef {
        number: "T-IMPP",
        name: "インペリアルドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FREE_RED: CardDef = CardDef {
        number: "T-FREER",
        name: "Freeredmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        attribute: Attribute::Free,
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BLUE_PLAIN: CardDef = CardDef {
        number: "T-BLUE",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        attribute: Attribute::Data,
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static RED2: CardDef = CardDef {
        number: "T-RED2",
        name: "Red2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A carrier whose top is a red Digimon isn't itself the "red Digimon in play" gate; use a
    // separate red Digimon on board for the inherited test.
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    static HAND_WATCHER: CardDef = CardDef {
        number: "T-HAND-WATCHER",
        name: "Hand observer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        effects: &[Effect::new(
            When::CardAddedToHand,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let crate::LiveEvent::CardAddedToHand { count, .. } = ctx.event.clone() else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: count as i32,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn assert_hand_routes(e: &Engine<'_>, added: &str, trashed: Option<&str>) {
        let added_cards: Vec<_> = e
            .events()
            .iter()
            .filter_map(|event| match event {
                ClientEvent::Moved {
                    to: Zone::Hand,
                    cards,
                    ..
                } => Some(cards),
                _ => None,
            })
            .flatten()
            .filter_map(|card| card.as_deref())
            .collect();
        assert_eq!(added_cards, [added], "only the add role entered hand");
        if let Some(trashed) = trashed {
            assert!(
                e.events().iter().any(|event| matches!(event,
                    ClientEvent::Moved { from: Zone::DeckTop, to: Zone::Trash, cards, .. }
                        if cards.iter().any(|card| card.as_deref() == Some(trashed))
                )),
                "the trash role moved directly from the public pool"
            );
        }
        assert_eq!(
            e.committed().memory,
            3,
            "HandAdded counted only the add role"
        );
    }

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: reveal Imperialdramon (add) + Free red (trash) + blue (rest). The blue is NOT
    // eligible, so it is the leftover placed at the deck bottom.
    #[test]
    fn on_play_adds_one_trashes_one_rest_to_bottom() {
        let reg = Registry::new(vec![
            &CARD,
            &IMP_PURPLE,
            &FREE_RED,
            &BLUE_PLAIN,
            &HAND_WATCHER,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX3-055".into()];
        g.players[0].battle.push(inst(1, &[HAND_WATCHER.number]));
        // deck (tail = top): Imperialdramon (offset 0), Free red (offset 1), blue (offset 2).
        g.players[0].deck = vec!["T-BLUE".into(), "T-FREER".into(), "T-IMPP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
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
                // ONE window: add takes Imperialdramon (first eligible), trash takes the
                // remaining Free red — greedy reproduces the old serial picks.
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    assert!(
                        e.game().players[0].deck.is_empty(),
                        "revealed cards are held outside Deck"
                    );
                    assert!(e.game().players[0].hand.is_empty());
                    assert!(e.game().players[0].trash.is_empty());
                    let decision = e.decision().unwrap().clone();
                    assert_eq!(
                        e.answer_choice(Answer::RoleIndices(vec![vec![0], vec![0]])),
                        StepResult::AwaitDecision
                    );
                    assert_eq!(
                        e.decision().unwrap(),
                        &decision,
                        "one card cannot fill both roles"
                    );
                    e = Engine::restore(e.snapshot(), &reg);
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_hand_routes(&e, "T-IMPP", Some("T-FREER"));
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-IMPP"),
            "Imperialdramon added to hand"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FREER"),
            "Free red trashed"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-FREER"),
            "trashed card not left in hand"
        );
        assert!(
            c.players[0].deck.iter().any(|x| x == "T-BLUE"),
            "ineligible blue to deck bottom"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-BLUE"),
            "blue never trashed"
        );
    }

    // Only 1 eligible revealed → it is ADDED (add resolves first); nothing left to trash.
    #[test]
    fn only_one_eligible_is_added_not_trashed() {
        let reg = Registry::new(vec![&CARD, &IMP_PURPLE, &BLUE_PLAIN, &HAND_WATCHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX3-055".into()];
        g.players[0].battle.push(inst(1, &[HAND_WATCHER.number]));
        // reveal: Imperialdramon + blue + blue (only the Imperialdramon is eligible).
        g.players[0].deck = vec!["T-BLUE".into(), "T-BLUE".into(), "T-IMPP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut trash_picks = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => resume_with_reveal_order(
                    &mut e,
                    Answer::Indices(
                        constraints
                            .complete_order(&selected, &selected)
                            .expect("valid default order"),
                    ),
                ),
                // ONE window: the add role takes the sole eligible; the trash role, drained by
                // the add, accepts only the empty set (greedy answers exactly that).
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    trash_picks += 1;
                    assert!(e.game().players[0].deck.is_empty());
                    resume_with_reveal_order(&mut e, greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    resume_with_reveal_order(&mut e, Answer::Number(options.len() as i32))
                }
                _ => resume_with_reveal_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            trash_picks, 1,
            "exactly one pick (the add); no trash pick when nothing is left"
        );
        assert_hand_routes(&e, "T-IMPP", None);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-IMPP"),
            "the sole eligible was added"
        );
        assert!(
            c.players[0].trash.is_empty(),
            "nothing trashed (nothing left after the add)"
        );
        assert_eq!(
            c.players[0].deck.iter().filter(|x| *x == "T-BLUE").count(),
            2,
            "both blues to bottom"
        );
    }

    // Inherited [All Turns]: with a red Digimon in play, a Wormmon digivolution card grants its host
    // ＜Retaliation＞; remove the red Digimon ⇒ no grant.
    #[test]
    fn inherited_retaliation_while_red_in_play() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &RED2]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        // Wormmon as a digivolution card under a purple carrier (iid 1).
        g.players[0].battle.push(inst(1, &["EX3-055", "T-CAR"]));
        g.players[0].battle.push(inst(2, &["T-RED2"])); // the red Digimon in play
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Retaliation,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Retaliation),
            "red in play ⇒ Retaliation"
        );
        let mut g2 = g.clone();
        g2.players[0].battle.pop(); // drop the red Digimon
        assert!(
            !crate::has_keyword(&g2, &reg, 1, Property::Retaliation),
            "no red ⇒ no Retaliation"
        );
    }

    // Regression: "a red Digimon in play" is the Digimon's CURRENT colour. A printed-blue
    // Digimon an effect made red (§2-2 gained colour, Q1728) IS red → ＜Retaliation＞. (The printed
    // read answered "blue" and withheld it.)
    #[test]
    fn inherited_retaliation_with_a_digimon_that_is_red_only_by_effect() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &BLUE_PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-055", "T-CAR"]));
        let mut other = inst(2, &["T-BLUE"]); // printed BLUE
        other.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Red),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(other);
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Retaliation,
            true,
        );
        assert!(crate::has_keyword(&g, &reg, 1, Property::Retaliation));
    }
    #[test]
    fn imperialdramon_name_is_eligible_without_purple_or_red() {
        static BLUE_IMP: CardDef = CardDef {
            number: "T-BLUE-IMP",
            name: "インペリアルドラモン：ドラゴンモード",
            card_type: CardType::Digimon,
            colors: &[Color::Blue, Color::Green],
            attribute: Attribute::Vaccine,
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLUE_IMP, &FREE_RED, &BLUE_PLAIN]);
        for add_imperialdramon in [true, false] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.memory = 5;
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].deck = vec![
                BLUE_PLAIN.number.into(),
                FREE_RED.number.into(),
                BLUE_IMP.number.into(),
            ];
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::PlayFromHand { player: 0, idx: 0 }),
                StepResult::AwaitDecision
            );
            let DecisionKind::ChooseRevealedRoles { options, .. } = &e.decision().unwrap().kind
            else {
                panic!("expected a single add/trash window");
            };
            let imperial = options.iter().position(|c| c == BLUE_IMP.number).unwrap();
            let free = options.iter().position(|c| c == FREE_RED.number).unwrap();
            let (add, trash) = if add_imperialdramon {
                (imperial, free)
            } else {
                (free, imperial)
            };
            assert_eq!(
                e.answer_choice(Answer::RoleIndices(vec![vec![add], vec![trash]])),
                StepResult::Idle
            );
            let (added, trashed) = if add_imperialdramon {
                (BLUE_IMP.number, FREE_RED.number)
            } else {
                (FREE_RED.number, BLUE_IMP.number)
            };
            assert_eq!(e.committed().players[0].hand, [added]);
            assert_eq!(e.committed().players[0].trash, [trashed]);
            assert_eq!(e.committed().players[0].deck, [BLUE_PLAIN.number]);
        }
    }
}
