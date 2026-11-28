//! EX6-053 LadyDevimon（レディーデビモン） — Digimon / Purple / Lv.5 / DP 6000 / play 7 / Ultimate / Virus / [Fallen Angel].
//! Digivolve: Purple·Yellow Lv.4: Cost 3 (§4-24 two single-colour OR lines).
//! [Effect]
//!   ＜Retaliation＞
//!   [On Play] [When Digivolving] If you have [Mirei Mikagura], delete 1 of your opponent's level 4 or
//!     lower Digimon. If you don't have one, you may play 1 [Mirei Mikagura] from your trash without
//!     paying the cost.
//! [Inherited]
//!   [All Turns] While this Digimon has the [Angel] or [Seven Great Demon Lords] trait, it gains
//!     ＜Scapegoat＞. (When this Digimon would be deleted other than by one of your effects, by deleting
//!     1 of your other Digimon, prevent that deletion.)
//! [Security] (none)

use crate::card_query::catalog::ex6_053 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_053::DELETE_PICK;
use crate::decision::prompt::catalog::ex6_053::PLAY_MIREI_GATE;

/// The named card [Mirei Mikagura] (alias-aware) — a Tamer.
fn is_mirei(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_1)
}

fn play_mirei_if_absent(ctx: &Ctx, activation: Option<&ActivationCtx>) -> RunResult {
    if !controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| is_mirei(d)) {
        if let Some(activation) = activation {
            play_one_card_from_zones_gated(
                activation,
                &[Zone::Trash],
                |card| (is_mirei)(&card),
                &PLAY_MIREI_GATE,
            )
        } else {
            play_one_card_from_zones_step(ctx, &[Zone::Trash], |card| is_mirei(&card))
        }
    } else {
        Ok(Outcome::Nothing)
    }
}

/// `[On Play]`/`[When Digivolving]` reads the second condition after any deletion.
fn on_play(ctx: &ActivationCtx) -> RunResult {
    if controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| is_mirei(d)) {
        if let Some(iid) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(4), false, &DELETE_PICK)?
        {
            Ok(Outcome::then_sequence(
                vec![Op::Delete { iid }],
                |ctx, _applied| play_mirei_if_absent(ctx, None),
            ))
        } else {
            play_mirei_if_absent(ctx, Some(ctx))
        }
    } else {
        play_mirei_if_absent(ctx, Some(ctx))
    }
}

/// Inherited `[All Turns]`: grant ＜Scapegoat＞ while the recipient's top card has [Angel] or
/// [Seven Great Demon Lords].
fn inherited_scapegoat_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card().is_some_and(|d| {
        crate::card_query::catalog::ex6_053::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex6_053::TRAIT_EXACT_2.matches(&d)
    })
}

pub static CARD: CardDef = CardDef {
    number: "EX6-053",
    name: "レディーデビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // §4-24: the printed Purple/Yellow Lv.4 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::FALLEN_ANGEL],
    properties: &[Property::Retaliation],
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
            "[On Play] [When Digivolving] If you have [Mirei Mikagura], delete 1 of your opponent's level 4 or lower Digimon. If you don't have one, you may play 1 [Mirei Mikagura] from your trash without paying the cost.",
            "【登場時】【進化時】自分の「御神楽ミレイ」がいるなら、Lv.4以下の相手のデジモン1体を消滅させる。自分の「御神楽ミレイ」がいないなら、自分のトラッシュから、「御神楽ミレイ」1枚をコストを支払わずに登場できる。",
            "【登場時】【進化時】若場上存在我方「御神樂米蕾」，消滅對方1隻Lv.4以下的數碼寶貝。若場上不存在我方「御神樂米蕾」，從我方廢卡區中，1張「御神樂米蕾」不需耗費消耗值即可登場。",
            "【登场时】【进化时】若我方的场上存在“御神乐美丽”，则消灭对方1只等级不高于Lv.4的数码宝贝。若我方的场上不存在“御神乐美丽”，则可以从我方的废弃区中，不支付费用登场1张“御神乐美丽”。",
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
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: inherited_scapegoat_condition,
            grants: &[Modifier::Keyword(Property::Scapegoat)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MIREI: CardDef = CardDef {
        number: "T-MIREI",
        name: "御神楽ミレイ",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-O4",
        name: "Oppfour",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-O5",
        name: "Oppfive",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A Lv.4 Digimon LadyDevimon can digivolve over so its [When Digivolving] fires.
    static LV4: CardDef = CardDef {
        number: "T-LV4",
        name: "Fourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // An [Angel]-trait Lv.5 top so the recipient carries the trait (for the inherited Scapegoat grant).
    static ANGEL_TOP: CardDef = CardDef {
        number: "T-ANG",
        name: "Angelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::ANGEL],
        ..CardDef::EMPTY
    };
    // A plain (no [Angel]/[SGDL]) Lv.5 top so the grant is OFF.
    static PLAIN_TOP: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn structure_retaliation_and_dual_lines() {
        assert!(
            CARD.properties.contains(&Property::Retaliation),
            "printed ＜Retaliation＞"
        );
        assert_eq!(
            CARD.digivolve.len(),
            2,
            "Purple/Yellow Lv.4 = two single-colour OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .all(|r| r.colors.len() == 1 && r.cost == 3)
        );
    }

    // [On Play] WITH [Mirei Mikagura] in play: delete 1 opponent Lv.4-or-lower Digimon.
    #[test]
    fn on_play_with_mirei_deletes_le4() {
        let reg = Registry::new(vec![&CARD, &MIREI, &OPP4, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 7;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX6-053".into()];
        g.players[0].battle.push(inst(5, &["T-MIREI"])); // Mirei in play (a Tamer)
        g.players[1].battle.push(inst(10, &["T-O4"])); // Lv.4 target
        g.players[1].battle.push(inst(11, &["T-O5"])); // Lv.5 not a target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only opp Lv.4-"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opp Lv.4 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "opp Lv.5 untouched"
        );
    }

    // [On Play] WITHOUT [Mirei Mikagura]: play 1 [Mirei Mikagura] from trash for free.
    #[test]
    fn on_play_without_mirei_plays_mirei_from_trash() {
        let reg = Registry::new(vec![&CARD, &MIREI, &LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-LV4"]));
        g.players[0].hand = vec!["EX6-053".into()];
        g.players[0].trash = vec!["T-MIREI".into()]; // Mirei in trash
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-MIREI")),
            "[Mirei Mikagura] (a Tamer) was played from trash for free (Tamers sit in the battle area)"
        );
    }

    // Inherited [All Turns]: ＜Scapegoat＞ granted while the recipient carries the [Angel] trait.
    #[test]
    fn inherited_grants_scapegoat_while_angel_trait() {
        let reg = Registry::new(vec![&CARD, &ANGEL_TOP, &PLAIN_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        // LadyDevimon buried under an [Angel]-trait top → the top card carries [Angel] → grant ON.
        g.players[0].battle.push(inst(1, &["EX6-053", "T-ANG"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Scapegoat,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Scapegoat),
            "＜Scapegoat＞ granted while the recipient has the [Angel] trait"
        );

        // A plain (no [Angel]/[SGDL]) top → grant OFF.
        let mut g2 = Game::new();
        g2.turn = 0;
        g2.phase = Phase::Main;
        g2.turn_count = 2;
        g2.next_iid = 30;
        g2.players[0].battle.push(inst(1, &["EX6-053", "T-PLAIN"]));
        assert!(
            !crate::has_keyword(&g2, &reg, 1, Property::Scapegoat),
            "no ＜Scapegoat＞ when the recipient lacks the [Angel]/[SGDL] trait"
        );
    }
}
