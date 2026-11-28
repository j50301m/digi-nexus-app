//! EX8-051 Proganomon（プロガノモン） — Black Digimon, Lv.5, DP 7000, play cost 7, Ultimate, Virus, [Mineral]/[LIBERATOR].
//! Digivolve: Black Lv.4: Cost 3 (printed same-colour cost-area line).
//! [Effect]
//!   ＜Collision＞ ＜Piercing＞ ＜Fragment ≪3≫＞ (When this Digimon would be deleted, by trashing any 3
//!     of its digivolution cards, it isn't deleted.)
//! [Inherited]
//!   When effects trash this card from a [Mineral] or [Rock] trait Digimon's digivolution cards,
//!     ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//! [Security] (none)
//!
//! - digivolve: only the printed Black Lv.4 cost-3 line (mono-black, no SDC per oracle).
//!
//! - The inherited trigger checks the original host traits captured before trashing.
//!
//! References: §16-37, §16-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_051::DEDIGIVOLVE_PICK;

/// The inherited-slot reactor: when an effect trashes this dv card, ＜De-Digivolve 1＞ an opponent
/// Digimon.
fn on_trashed_dedigivolve(ctx: &Ctx) -> RunResult {
    let Event::ThisDigivolutionCardTrashed { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)? {
            Some(target) => Outcome::Sequence(vec![Op::DeDigivolve {
                iid: target,
                max: 1,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX8-051",
    name: "プロガノモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MINERAL, crate::TypeTrait::LIBERATOR],
    properties: &[
        Property::Collision,
        Property::Piercing,
        Property::Fragment { count: 3 },
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: None,
        text: PromptText::new(
            "When effects trash this card from a [Mineral] or [Rock] trait Digimon's digivolution cards, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
            "このカードが特徴に「鉱物型」/「鉱石型」を持つデジモンの進化元から効果で破棄されたとき、相手のデジモン1体を≪退化1≫。",
            "這張卡片因效果而從擁有「礦物型」/「礦石型」特徵的數碼寶貝進化元中被廢除時，將對方1隻數碼寶貝《退化1》。",
            "当此卡牌因效果从拥有“矿物型”/“矿石型”特征的数码宝贝进化源中被丢弃时，将对方的1只数码宝贝《退化1》。",
        ),
    }],
    effects: &[Effect::new(
        When::ThisDigivolutionCardTrashed,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtTrigger(|ctx| {
                trashed_from_host_with_traits(
                    ctx,
                    &[
                        &crate::card_query::catalog::ex8_051::TRAIT_EXACT_1,
                        &crate::card_query::catalog::ex8_051::TRAIT_EXACT_2,
                    ],
                )
            })),
            run: |ctx| on_trashed_dedigivolve(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Rock]-trait Lv.4 host over Proganomon (so the effect-trash sits under a valid host).
    static ROCK_HOST: CardDef = CardDef {
        number: "T-RH",
        name: "Rockhostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ROCK],
        ..CardDef::EMPTY
    };
    // A p1 [Main] deleter that trashes the bottom dv card (index 0 = Proganomon) of iid 1.
    static TRASHER: CardDef = CardDef {
        number: "T-TR",
        name: "Trashmon",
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
                        crate::OpData::TrashDigivolutionAt {
                            iid: ctx.game.test_reference(1),
                            stack_indices: vec![0]
                                .into_iter()
                                .map(|position| {
                                    crate::SelectedUnderCardData::test_selected(
                                        ctx.game.test_reference(1),
                                        position,
                                    )
                                })
                                .collect(), // the bottom card = Proganomon,
                            count: None,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // An opponent Digimon with a dv card to strip.
    static UNDER: CardDef = CardDef {
        number: "T-U",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_TOP: CardDef = CardDef {
        number: "T-OT",
        name: "Opptopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Proganomon's OWN top face carries ＜Collision＞/＜Piercing＞ (printed keywords).
    #[test]
    fn printed_keywords_on_top() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX8-051"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Collision),
            "printed ＜Collision＞"
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "printed ＜Piercing＞"
        );
    }

    // Inherited reactor: an effect trashing Proganomon from a dv stack ＜De-Digivolve 1＞s an opponent.
    // Driven through the real engine (a p1 [Main] trashes the dv card). Revert-sensitive: without the
    // body the opponent's stack is unchanged.
    #[test]
    fn effect_trash_dedigivolves_opponent() {
        let reg = Registry::new(vec![&CARD, &ROCK_HOST, &TRASHER, &UNDER, &OPP_TOP]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn so p1 can ActivateMain
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        // p0's Digimon: Rockhostmon over Proganomon (Proganomon at stack index 0).
        g.players[0].battle.push(inst(1, &["EX8-051", "T-RH"]));
        g.players[1].battle.push(inst(9, &["T-TR"]));
        // p0's opponent (p1) also has a Digimon to De-Digivolve — but the trasher is p1's; the reactor
        // owner is p0, so its "opponent" is p1. Give p1 a 2-card stack to strip.
        g.players[1].battle.push(inst(20, &["T-U", "T-OT"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack().iter().any(|x| x == "EX8-051")),
            "Proganomon was trashed from the digivolution cards"
        );
        let target = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("target");
        assert_eq!(
            target.stack(),
            vec!["T-U".to_string()],
            "＜De-Digivolve 1＞ peeled the opponent's top dv card"
        );
    }
}
