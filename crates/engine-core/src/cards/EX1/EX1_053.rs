//! EX1-053 MetalEtemon（メタルエテモン） — Digimon / Black / Lv.6 / DP 10000 / play 11 / Mega / Virus / [Cyborg].
//! Digivolve: Black Lv.5: Cost 3.
//! [Effect]
//!   [Opponent's Turn] For each Digimon card with [Etemon] in its name in your trash, this Digimon
//!     gets +1000 DP.
//!   [On Deletion] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. (Trash 1 card from the top of one
//!     of your opponent's Digimon. If it has no digivolution cards, or becomes a level 3 Digimon, you
//!     can't trash any more cards.)
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: (no official Q&A)

use crate::card_query::catalog::ex1_053 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_053::DEDIGI_PICK;
/// `[On Deletion]`: ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
fn on_deletion_dedigivolve(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI_PICK)? {
        Some(target) => Ok(Outcome::Sequence(vec![Op::DeDigivolve {
            iid: target,
            max: 1,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "EX1-053",
    name: "メタルエテモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. (Trash 1 card from the top of one of your opponent's Digimon. If it has no digivolution cards, or becomes a level 3 Digimon, you can't trash any more cards.)",
            "【消滅時】相手のデジモン1体を≪退化1≫（相手のデジモンに重ねられたカードを、上から1枚破棄する。進化元がなくなるか、Lv.3のデジモンになったらそれ以上破棄できない）する。",
            "【消滅時】將對方1隻數碼寶貝《退化1》（從最上面開始廢除1張對方疊在數碼寶貝上的卡片。若進化元消失，或成為Lv.3的數碼寶貝就無法再廢除）。",
            "【消灭时】将对方的1只数码宝贝《退化1》（丢弃重叠在对方数码宝贝最上方的1张卡牌。若已无任何进化源，或数码宝贝达到Lv.3则不再丢弃）。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion_dedigivolve(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Counted {
            count: |pctx| {
                pctx.count_trash(pctx.controller, |d| {
                    d.printed_card_type() == CardType::Digimon && query::PRINTED_1.matches(&d)
                })
                .nonzero()
            },
            grants: &[CountedModifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // Two Digimon whose names contain "Etemon" (for the trash count).
    static ETE: CardDef = CardDef {
        number: "T-ETE",
        name: "エテモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static SUPERETE: CardDef = CardDef {
        number: "T-SETE",
        name: "SuperStarmon エテモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // A non-Etemon Digimon in trash (must NOT count).
    static OTHER: CardDef = CardDef {
        number: "T-OTHER",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // An opponent Digimon stack to ＜De-Digivolve＞ (a Champion over a Rookie under-card).
    static OPP_TOP: CardDef = CardDef {
        number: "T-OTOP",
        name: "OppTopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_UNDER: CardDef = CardDef {
        number: "T-OUND",
        name: "OppUndermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A colourless [Main] Option that deletes iid 1 (to fire the [On Deletion]).
    static SAC: CardDef = CardDef {
        number: "T-SAC",
        name: "Sacmon",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(1),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Opponent's Turn]: +1000 per [Etemon]-name Digimon in trash; non-Etemon cards don't count.
    #[test]
    fn plus_1000_per_etemon_in_trash_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &ETE, &SUPERETE, &OTHER]);
        let mut g = Game::new();
        g.turn = 1; // [Opponent's Turn] — MetalEtemon's controller is p0
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX1-053"]));
        g.players[0].trash = vec!["T-ETE".into(), "T-SETE".into(), "T-OTHER".into()];
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 10000 + 2000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            10000 + 2000,
            "+1000 for each of the two [Etemon]-name Digimon (the non-Etemon is ignored)"
        );
        // [Your Turn] → the [Opponent's Turn] boost is dormant.
        g.turn = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 10000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            10000,
            "boost is [Opponent's Turn]-scoped"
        );
    }

    // [On Deletion]: MetalEtemon is deleted → ＜De-Digivolve 1＞ trims an opponent Digimon's top card.
    #[test]
    fn on_deletion_dedigivolves_opponent() {
        let reg = Registry::new(vec![&CARD, &SAC, &OPP_TOP, &OPP_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX1-053"])); // will be deleted
        g.players[0].hand = vec!["T-SAC".into()];
        g.players[1].battle.push(inst(10, &["T-OUND", "T-OTOP"])); // 2-card stack (top = OppTopmon)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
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
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "MetalEtemon was deleted"
        );
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp Digimon survives");
        assert_eq!(
            opp.stack(),
            vec!["T-OUND".to_string()],
            "＜De-Digivolve 1＞ trashed the top card"
        );
    }
}
