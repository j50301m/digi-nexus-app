//! ST10-12 LadyDevimon（レディーデビモン） — Purple Digimon, Lv.5, DP 6000, play cost 6, Ultimate, [Fallen Angel],
//! Virus.
//! Digivolve: 3 from a Lv.4 Purple OR Yellow.
//! Effect: [When Digivolving] You may trash 1 card in your hand to reveal the top 3 cards of your
//!         deck. Add 1 yellow and 1 purple card with [Angel], [Archangel], or [Fallen Angel] in
//!         their traits among them to your hand. Place the remaining cards at the bottom of your
//!         deck in any order.
//! Inherited: [Your Turn] All of your yellow Digimon gain ＜Retaliation＞. (When this Digimon is
//!            deleted after losing a battle, delete the Digimon it was battling.)
//! Security: (none)

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::st10_12::GROUP_YELLOW_ANGEL;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::st10_12::GROUP_PURPLE_ANGEL;

use crate::decision::prompt::catalog::st10_12::ADD_PURPLE_ANGEL;
use crate::decision::prompt::catalog::st10_12::ADD_YELLOW_ANGEL;
use crate::decision::prompt::catalog::st10_12::PICK_HAND_TO_TRASH;
use crate::decision::prompt::catalog::st10_12::TRASH_TO_REVEAL;

fn is_angel_card(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::st10_12::TRAIT_EXACT_1.matches(d)
        || crate::card_query::catalog::st10_12::TRAIT_EXACT_2.matches(d)
        || crate::card_query::catalog::st10_12::TRAIT_EXACT_3.matches(d)
}

const WHEN_DIGIVOLVING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.own_hand().is_empty() {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_TO_REVEAL),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &PICK_HAND_TO_TRASH,
        }),
        benefit: &EffectStage::Process(|ctx, _| reveal_and_add_angels(ctx)),
    }),
};

fn reveal_and_add_angels(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let angel_of = |r: &RevealedCard, color: Color| r.has_color(color) && is_angel_card(r);
            // ONE window: the two adds are roles over the same reveal, so one physical card fills one
            // slot (the window's cross-role exclusion).
            let yellow_offsets = revealed_offsets_where(&revealed, |r| angel_of(r, Color::Yellow));
            let purple_offsets = revealed_offsets_where(&revealed, |r| angel_of(r, Color::Purple));
            let sets = ctx.pick_roles_from_revealed_prompt(
                &revealed,
                vec![
                    RevealRoleSpec {
                        label: ADD_YELLOW_ANGEL.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_YELLOW_ANGEL.clone()),
                            eligible: joint_first_role_cands(&yellow_offsets, &purple_offsets),
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_PURPLE_ANGEL.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_PURPLE_ANGEL.clone()),
                            eligible: purple_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            let mut to_hand_offsets: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
            to_hand_offsets.extend(sets.get(1).cloned().unwrap_or_default());
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}
pub static CARD: CardDef = CardDef {
    number: "ST10-12",
    name: "レディーデビモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::FALLEN_ANGEL],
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
            "[When Digivolving] You may trash 1 card in your hand to reveal the top 3 cards of your deck. Add 1 yellow and 1 purple card with [Angel], [Archangel], or [Fallen Angel] in their traits among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
            "【進化時】自分の手札を1枚破棄することで、自分のデッキの上から3枚オープンする。その中の特徴に「天使型」か「大天使型」か「堕天使型」を持つ黄と紫のカード1枚ずつを手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
            "【進化時】廢除我方手牌1張，並從我方卡組最上面翻開3張卡片。將其中擁有「天使型」或「大天使型」或「墮天使型」特徵的黃色和紫色卡片各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【进化时】可丢弃我方的1张手牌，并翻开我方卡组最上方的3张卡牌。将其中1张拥有“天使型”或“大天使型”或“堕天使型”特征的黄色卡牌和1张拥有“天使型”或“大天使型”或“堕天使型”特征的紫色卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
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
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::YourColor(Color::Yellow),
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Retaliation)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static P4: CardDef = CardDef {
        number: "T-P4",
        name: "Purple4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static YANGEL: CardDef = CardDef {
        number: "T-YANGEL",
        name: "YellowAngelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::ARCHANGEL],
        ..CardDef::EMPTY
    };
    static PANGEL: CardDef = CardDef {
        number: "T-PANGEL",
        name: "PurpleAngelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::FALLEN_ANGEL],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DRAW: CardDef = CardDef {
        number: "T-DRAW",
        name: "Drawmon",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static YEL: CardDef = CardDef {
        number: "T-YEL",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static PUR: CardDef = CardDef {
        number: "T-PUR",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &P4, &YANGEL, &PANGEL, &PLAIN, &DRAW, &YEL, &PUR,
        ])
    }

    #[test]
    fn when_digivolving_trashes_one_then_adds_a_yellow_and_a_purple_angel() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10; // headroom for the cost-3 digivolve
        g.players[0].battle.push(stack_of(1, &["T-P4"])); // a Lv.4 purple base
        g.players[0].hand = vec!["ST10-12".into()];
        // top→down after the §8-1-3 draw consumes T-DRAW: T-YANGEL, T-PANGEL, T-PLAIN.
        g.players[0].deck = vec![
            "T-PLAIN".into(),
            "T-PANGEL".into(),
            "T-YANGEL".into(),
            "T-DRAW".into(),
        ];
        let mut e = Engine::new(g, &reg);
        // Digivolve LadyDevimon onto the Lv.4 purple base → [When Digivolving] asks "you may …".
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        // Yes: the lone hand card to trash (the drawn T-DRAW), then ONE merged window — the
        // yellow angel (option 0) and the purple angel (option 1).

        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::RoleIndices(vec![vec![0], vec![1]])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].trash.iter().any(|x| x == "T-DRAW")); // the cost
        assert!(c.players[0].hand.iter().any(|x| x == "T-YANGEL")); // added
        assert!(c.players[0].hand.iter().any(|x| x == "T-PANGEL")); // added
        assert!(!c.players[0].hand.iter().any(|x| x == "T-PLAIN")); // to the bottom
    }

    #[test]
    fn when_digivolving_may_decline() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["T-P4"]));
        g.players[0].hand = vec!["ST10-12".into()];
        g.players[0].deck = vec!["T-YANGEL".into(), "T-DRAW".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        // Decline → no trash, no reveal; only the §8-1-3 draw (T-DRAW) reached the hand.
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].trash.is_empty());
        assert!(c.players[0].hand.iter().any(|x| x == "T-DRAW"));
        assert!(!c.players[0].hand.iter().any(|x| x == "T-YANGEL"));
    }

    #[test]
    fn inherited_grants_retaliation_only_to_yellow() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.phase = Phase::Main;
        g.turn_count = 1;
        // LadyDevimon as an inherited card under a yellow carrier (iid 1).
        g.players[0].battle.push(stack_of(1, &["ST10-12", "T-YEL"]));
        g.players[0].battle.push(stack_of(2, &["T-YEL"])); // a yellow Digimon
        g.players[0].battle.push(stack_of(3, &["T-PUR"])); // a purple Digimon
        let e = Engine::new(g, &reg);
        let c = e.committed();
        crate::persistent_test_support::assert_keyword_outcome(
            c,
            &reg,
            1,
            Property::Retaliation,
            true,
        );
        assert!(has_keyword(c, &reg, 1, Property::Retaliation)); // yellow carrier
        crate::persistent_test_support::assert_keyword_outcome(
            c,
            &reg,
            2,
            Property::Retaliation,
            true,
        );
        assert!(has_keyword(c, &reg, 2, Property::Retaliation)); // yellow
        assert!(!has_keyword(c, &reg, 3, Property::Retaliation)); // purple ⇒ no grant
    }

    // Joint satisfiability (§1-3-2): the reveal holds a DUAL yellow+purple angel (in BOTH roles'
    // sets) and a yellow-only angel; the purple role has no other candidate. LOAD-BEARING
    // ordering: the dual is ON TOP, so the greedy answer would take it for the yellow role and
    // starve the purple role unless the pre-filter reserves it.
    #[test]
    fn overlap_prefilter_keeps_purple_role_fillable() {
        static MASTE: CardDef = CardDef {
            number: "T-MASTE",
            name: "マスティモン Test",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow, Color::Purple],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(12),
            traits: &[crate::TypeTrait::ANGEL],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &P4, &MASTE, &YANGEL, &PLAIN, &DRAW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["T-P4"]));
        g.players[0].hand = vec!["ST10-12".into()];
        // tail = top; the §8-1-3 draw consumes T-DRAW, then reveal 3 = MASTE(o0), YANGEL(o1),
        // PLAIN(o2).
        g.players[0].deck = vec![
            "T-PLAIN".into(),
            "T-YANGEL".into(),
            "T-MASTE".into(),
            "T-DRAW".into(),
        ];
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
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-YANGEL"),
            "the yellow-only angel fills the yellow role"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-MASTE"),
            "the dual angel is kept for (and added by) the purple role"
        );
    }
}
