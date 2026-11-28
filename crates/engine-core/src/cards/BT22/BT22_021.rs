//! BT22-021 Shellmon（シェルモン） — Digimon / Blue / Lv.4 / DP 5000 / play 5 / Champion / Data /
//!   [Mollusk][LIBERATOR]. (Rule) Trait: Has [Aquatic] Type.
//! Digivolve: Blue Lv.3: Cost 2.
//! [Effect]
//!   ＜Decode (Lv.3 w/[Aqua]/[Sea Animal] in any trait)＞ (When this Digimon would leave the battle
//!     area other than in battle, you may play 1 level 3 Digimon card with [Aqua] or [Sea Animal] in
//!     any of its traits from this Digimon's digivolution cards without paying the cost.)
//!   [On Play] [When Digivolving] You may place 1 level 5 or lower Digimon card with [Aqua] or
//!     [Sea Animal] in any of its traits from your hand as any of your Digimon's bottom digivolution
//!     card.
//! [Inherited] ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! [Security] (none)
//!
//! Q&A references: Q3377.

use crate::cards::prelude::*;

static DEC: DecodeSpec = DecodeSpec {
    trait_fragments: &["水棲"],
    level: Some(3),
    ..DecodeSpec::EMPTY
};

use crate::decision::prompt::catalog::bt22_021::PLACE_GATE;
use crate::decision::prompt::catalog::bt22_021::PLACE_HAND_PICK;
use crate::decision::prompt::catalog::bt22_021::PLACE_HOST_PICK;

/// Whether a def is a Lv.5-or-lower Digimon card with [Aquatic] or [Sea Animal] in any trait.
fn le5_aqua_sea(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|lv| lv <= 5)
        && has_aqua_trait(&d, &crate::card_query::catalog::bt22_021::TRAIT_CONTAINS_1)
}

/// `[On Play]/[When Digivolving]`: optionally place a Lv.5-or-lower [Aquatic]/[Sea Animal] hand
/// Digimon as any of your Digimon's bottom digivolution card.
fn place_from_hand(ctx: &ActivationCtx) -> RunResult {
    let hand_targets: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(le5_aqua_sea))
        .map(|(i, _)| i)
        .collect();
    let hosts = ctx.all_digimons(Filter::your_digimon());
    if hand_targets.is_empty() || hosts.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLACE_GATE, |ctx| {
        let opts: Vec<CardId> = hand_targets
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some((selected, host)) = ctx.choose_cards_and_host(
            opts,
            vec![CardZone::Hand; hand_targets.len()],
            (1, 1),
            &hosts,
            false,
            &PLACE_HAND_PICK,
            &PLACE_HOST_PICK,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = selected
            .first()
            .and_then(|&position| hand_targets.get(position))
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![
            Op::PlaceHandCardUnderAsDigivolution {
                host,
                hand_index,
                bottom: true,
            },
        ]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-021",
    name: "シェルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MOLLUSK, crate::TypeTrait::LIBERATOR],
    rule_traits: &["水棲型"],
    properties: &[Property::Decode { spec: &DEC }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] You may place 1 level 5 or lower Digimon card with [Aqua] or [Sea Animal] in any of its traits from your hand as any of your Digimon's bottom digivolution card.",
            "【登場時】【進化時】自分の手札から、特徴に「水棲」を含むLv.5以下のデジモンカード1枚を自分のデジモンの進化元の下に置ける。",
            "【登場時】【進化時】從我方手牌中，可將1張含有「水棲」特徵Lv.5以下的數碼寶貝卡放置在我方數碼寶貝的進化元下面。",
            "【登场时】【进化时】可以从我方的手牌中，将1张特征中包含“水栖”且等级不高于Lv.5的数码宝贝卡牌置于我方数码宝贝的进化源最下方。",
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
                run: |ctx| place_from_hand(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| place_from_hand(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Jamming)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static AQ3: CardDef = CardDef {
        number: "T-AQ3",
        name: "Aq3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::SEA_ANIMAL],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn structure_decode_spec_and_inherited_jamming() {
        assert!(matches!(
            CARD.properties.first(),
            Some(Property::Decode { spec }) if spec.level == Some(3)
        ));
        assert!(
            DEC.matches(&AQ3),
            "「特徴に「水棲」を含む」 reads 水棲哺乳類型"
        );
        assert!(
            CARD.rule_traits.contains(&"水棲型"),
            "(Rule) Trait: Has [Aquatic]"
        );
        assert_eq!(CARD.persistent.len(), 1, "inherited ＜Jamming＞ grant");
    }

    // [On Play]: play Shellmon, place a Lv.3 [Sea Animal] hand card as Shellmon's bottom dvc.
    #[test]
    fn on_play_places_hand_card_as_bottom_dvc() {
        let reg = Registry::new(vec![&CARD, &AQ3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT22-021".into(), "T-AQ3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(
                        &e.decision().expect("selection").kind,
                    );
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![options.into_iter().next().unwrap_or(0)]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let shell = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 30)
            .expect("Shellmon on field");
        assert_eq!(
            shell.stack_bottom().map(String::as_str),
            Some("T-AQ3"),
            "placed at bottom"
        );
        assert_eq!(shell.stack().len(), 2, "Aq3 under Shellmon");
    }

    // [When Digivolving] (effect index 1): digivolving into Shellmon also offers to place a
    // Lv.5-or-lower [Aquatic]/[Sea Animal] hand card as any friendly Digimon's bottom dvc.
    #[test]
    fn when_digivolving_places_hand_card_as_bottom_dvc() {
        let reg = Registry::new(vec![&CARD, &AQ3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-AQ3"], false)); // digivolve source
        g.players[0].hand = vec!["BT22-021".into(), "T-AQ3".into()];
        g.players[0].deck = vec!["T-AQ3".into()]; // §8-1-3 draw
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(
                        &e.decision().expect("selection").kind,
                    );
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![options.into_iter().next().unwrap_or(0)]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let shell = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Shellmon on field");
        assert_eq!(
            shell.stack_bottom().map(String::as_str),
            Some("T-AQ3"),
            "placed at bottom"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Jamming);
    }
}
