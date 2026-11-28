//! BT6-024 Mojyamon（モジャモン） — Blue Digimon, Lv.4, DP 5000, play cost 5, Champion, [Elusive Beast], Vaccine.
//! Digivolve: Blue Lv.3: Cost 2.
//! Effect: [Your Turn] While your opponent has no Digimon with digivolution cards in play, this
//!         Digimon gains ＜Jamming＞. (This Digimon can't be deleted in battles against Security
//!         Digimon.)
//! Inherited: [When Attacking] Trash 1 digivolution card from the bottom of 1 of your opponent's
//!            Digimon.
//! Security: (none)
//!
//! Q&A references: Q1417.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_024::TRASH_BOTTOM_PROMPT;

/// True when the controller's OPPONENT has ≥1 battle-area Digimon WITH digivolution cards.
fn opponent_has_digimon_with_digivolution(pctx: &PersistentCtx) -> bool {
    let opp = 1 - pctx.controller;
    pctx.game.battle(opp).any(|inst| {
        inst.digivolution_len() >= 1
            && top_card_def(pctx.game, pctx.registry, inst.iid()).is_some_and(|d| d.is_digimon())
    })
}

fn jamming_while_opp_no_digivolution_condition(pctx: &PersistentCtx) -> bool {
    !opponent_has_digimon_with_digivolution(pctx)
}

fn inherited_trash_bottom(ctx: &Ctx) -> RunResult {
    let target =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TRASH_BOTTOM_PROMPT)?;
    Ok(Outcome::Sequence(
        target
            .into_iter()
            .map(|iid| Op::TrashBottomDigivolution {
                iid,
                count: Declared::Fixed(1),
            })
            .collect(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-024",
    name: "モジャモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::RARE_ANIMAL],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] Trash 1 digivolution card from the bottom of 1 of your opponent's Digimon.",
            "【アタック時】相手のデジモン1体の進化元を、下から1枚破棄する。",
            "【攻擊時】從最下面廢除對方1隻數碼寶貝的進化元卡1張。",
            "【攻击时】丢弃对方1只数码宝贝最下方的1张进化源。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| inherited_trash_bottom(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: jamming_while_opp_no_digivolution_condition,
            grants: &[Modifier::Keyword(Property::Jamming)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        // DP 1000 (below the attacked opponent's 2000) so the opponent WINS the §14 battle and
        // survives — the inherited [When Attacking] trash fires on declaration (before the battle),
        // so the assertions can observe the opponent's reduced stack on a still-living instance.
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_UNDER: CardDef = CardDef {
        number: "T-OUND",
        name: "Oundmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn jamming_while_opponent_has_none_with_digivolution() {
        let reg = Registry::new(vec![&CARD, &TOP, &OPP, &OPP_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(stack_of(1, &["BT6-024"], false)); // Mojyamon active top
        g.players[1].battle.push(stack_of(10, &["T-OPP"], false)); // bare opponent Digimon
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Jamming,
            true,
        );
        assert!(crate::has_keyword(&g, &reg, 1, Property::Jamming));

        // opponent has a Digimon WITH digivolution cards ⇒ no ＜Jamming＞.
        let mut g2 = Game::new();
        g2.turn = 0;
        g2.players[0].battle.push(stack_of(1, &["BT6-024"], false));
        g2.players[1]
            .battle
            .push(stack_of(10, &["T-OUND", "T-OPP"], false));
        assert!(!crate::has_keyword(&g2, &reg, 1, Property::Jamming));
    }

    #[test]
    fn inherited_trashes_opponent_bottom_digivolution() {
        let reg = Registry::new(vec![&CARD, &TOP, &OPP, &OPP_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // Attacker (T-TOP over Mojyamon); opponent Digimon with a bottom under-card to trash.
        g.players[0]
            .battle
            .push(stack_of(1, &["BT6-024", "T-TOP"], false));
        g.players[1]
            .battle
            .push(stack_of(10, &["T-OUND", "T-OPP"], true)); // suspended target, stack [under, top]
        let mut e = Engine::new(g, &reg);
        // The inherited [When Attacking] (Mojyamon is buried under T-TOP) prompts a labeled pick
        // even with a single legal target; answer it with the only opponent Digimon.
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("survives");
        assert_eq!(opp.stack().len(), 1, "bottom digivolution card trashed");
        assert_eq!(
            opp.stack_top().map(String::as_str),
            Some("T-OPP"),
            "top unchanged"
        );
        assert!(
            c.players[1]
                .trash
                .iter()
                .any(|card| card.number() == &"T-OUND".to_string()),
            "the under-card went to trash"
        );
    }

    /// The Japanese face prints 「珍獣型」; the English face mistranslates it as [Elusive Beast], so a
    /// requirement line written from the English face missed this card.
    #[test]
    fn a_line_requiring_the_printed_type_accepts_this_card() {
        let line = DigivolveReq {
            traits: &["珍獣型"],
            ..DigivolveReq::EMPTY
        };
        assert!(
            line.traits
                .iter()
                .all(|t| crate::TraitRef::test_exact(t).matches(&crate::LiveCard::loose(&CARD)))
        );
        assert!(
            !crate::TraitRef::test_exact("Elusive Beast").matches(&crate::LiveCard::loose(&CARD))
        );
    }
}
