//! ST18-05 Muchomon（ムーチョモン） — Green Digimon, Lv.3, DP 1000, play cost 3, Rookie, [Avian], Data.
//! Digivolve: Green Lv.2: Cost 0.
//! Effect: [All Turns] [Once Per Turn] When effects suspend this Digimon, 1 of your Digimon with
//!         [Avian] or [Bird] in any of its traits or the [Vortex Warriors] trait gets +3000 DP
//!         until the end of your opponent's turn.
//! Inherited: ＜Piercing＞
//! Security: (none)

use crate::card_query::catalog::st18_05 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st18_05::BUFF_PROMPT;

/// 「特徴に「鳥」を含むか特徴に「ヴォルテクスウォリアー」を持つ自分のデジモン」 — a fragment read
/// for the 含む half, an exact read for the 持つ half.
fn avian_bird_or_vortex(d: &impl CardTraits) -> bool {
    d.matches_trait(&query::TRAIT_CONTAINS_AVIAN_BIRD)
        || d.matches_trait(&query::TRAIT_EXACT_VORTEX_WARRIORS)
}

fn on_suspended_by_effect(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "When EFFECTS suspend THIS Digimon": only this card, only an effect-caused suspend (V3).
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| m.iid == me && m.by_effect) {
        return Ok(Outcome::Nothing);
    }
    // "1 of your Digimon with [Avian]/[Bird] or [Vortex Warriors] in its traits gets +3000 DP."
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| avian_bird_or_vortex(&d))
        })
        .collect();
    let Some(t) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &BUFF_PROMPT)?
        .into_iter()
        .next()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: t,
        delta: 3000,
        duration: until_their_turn_end(ctx),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST18-05",
    name: "ムーチョモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::AVIAN],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[All Turns] [Once Per Turn]",
            "【お互いのターン】[ターンに1回]",
            "【雙方回合】［每回合1次］",
            "【双方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[All Turns] [Once Per Turn] When effects suspend this Digimon, 1 of your Digimon with [Avian] or [Bird] in any of its traits or the [Vortex Warriors] trait gets +3000 DP until the end of your opponent's turn.",
            "【お互いのターン】[ターンに1回]このデジモンが効果でレストしたとき、相手のターン終了まで、特徴に「鳥」を含むか特徴に「ヴォルテクスウォリアー」を持つ自分のデジモン1体をDP+3000。",
            "【雙方回合】［每回合1次］此數碼寶貝因效果而休息時，在對方回合結束前，我方1隻含有「鳥」特徵或擁有「渦旋戰士」特徵的數碼寶貝的DP值+3000。",
            "【双方的回合】[每回合1次]当此数码宝贝因效果转换为休息状态时，直到对方的回合结束为止，我方1只特征中包含“鸟”或拥有“旋风战士”特征的数码宝贝DP+3000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenSuspended,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_suspended_by_effect(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Piercing)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A minimal test card whose [Main] effect suspends a chosen Digimon (an `Op::Suspend`).
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUS",
        name: "Susmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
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
                    let t = ctx.pick_digimon(crate::FilterData::any_digimon(), false)?;
                    Ok(match t {
                        Some(iid) => crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                            iid: ctx.game.test_reference(iid),
                        }]),
                        None => crate::OutcomeData::Nothing,
                    })
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static AVIAN: CardDef = CardDef {
        number: "T-AV",
        name: "Avmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::AVIAN],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Susmon's [Main] suspends Muchomon (an effect-suspend) → Muchomon's reactor gives the Avian
    // Digimon +3000 DP.
    #[test]
    fn effect_suspend_triggers_dp_buff() {
        let reg = Registry::new(vec![&CARD, &SUSPENDER, &AVIAN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle = vec![
            inst(1, &["ST18-05"], false), // Muchomon
            inst(2, &["T-AV"], false),    // Avian → buff target
            inst(3, &["T-SUS"], false),   // Susmon
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. }
                    if options.contains(&1) && options.contains(&3) =>
                {
                    // Susmon's "suspend any" → suspend Muchomon (iid 1).
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseDigimon { .. } => {
                    // Muchomon's reactor: give the Avian (iid 2) +3000.
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                other => panic!("unexpected {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            4000 + 3000,
            "the Avian Digimon gains +3000 DP from Muchomon's effect-suspend reactor"
        );
    }

    // A DECLARATION suspend (Muchomon attacks → suspends itself, NOT by an effect) must NOT trigger.
    #[test]
    fn attack_self_suspend_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &AVIAN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["ST18-05"], false), inst(2, &["T-AV"], false)];
        g.players[1].battle = vec![inst(5, &["T-AV"], true)]; // a suspended target to attack
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(5),
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            4000,
            "attacking (a declaration suspend, not an effect) must NOT trigger the +3000"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Piercing);
    }
}
