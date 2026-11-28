//! EX4-030 Kuzuhamon（クズハモン） — Digimon / Yellow·Blue / Lv.6 / DP 11000 / play cost 12 / Mega / Data /
//!   [Shaman]. Digivolve: Yellow/Blue 3 from Lv.5.
//! [Effect]
//!   This card/Digimon is also treated as having [Sakuyamon] in its name.
//!   [When Digivolving] You may use an Option card with a cost of 5 or less in your hand without
//!     paying the cost.
//!   [Your Turn] [Once Per Turn] When you use an Option card with a cost of 2 or more, you may play 1
//!     [Taomon] or 1 level 4 or lower yellow or blue Digimon card from this Digimon's digivolution
//!     cards without paying the cost.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q3475 — the (Rule) "Also treated as having [Sakuyamon] in its name": this card CAN be chosen
//!   for text specifying cards with [Sakuyamon] IN THEIR NAMES, but CANNOT be chosen for text
//!   specifying cards with the NAME [Sakuyamon] (a contains-only alias). Q3471/Q5499–5502 (option-use)
//!   mirror the other Renamon-line inherited boxes.
//!
//! - digivolve: printed Yellow/Blue Lv.5 line = TWO single-colour OR lines.
//!
//! References: §2-3-4-4.

use crate::card_query::catalog::ex4_030 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_030::PLAY_GATE;
use crate::decision::prompt::catalog::ex4_030::PLAY_PICK;
use crate::decision::prompt::catalog::ex4_030::USE_OPTION_GATE;
use crate::decision::prompt::catalog::ex4_030::USE_OPTION_PICK;

/// A digivolution-card candidate for effect[1]: a Digimon-typed under-card that is [Taomon]
/// (alias-aware) OR a Lv.≤4 yellow-or-blue Digimon card.
fn play_candidate(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && PlayUsePermission::PlayOnly.action_for(d).is_some()
        && (query::NAME_EXACT_1.matches(&d)
            || (d.printed_level().matches(|lv| lv <= 4)
                && (d.printed_colors().contains(&Color::Yellow)
                    || d.printed_colors().contains(&Color::Blue))))
}

fn when_digivolving_use_option(ctx: &ActivationCtx) -> RunResult {
    // "an Option card with a cost of 5 or less in your hand" — hand sources only (not under-Tamer).
    let cands: Vec<(SelectionSource, CardId)> =
        free_option_candidates(ctx, FreeOptionSources::Hand, |d| {
            ctx.option_use_cost(ctx.controller, CardZone::Hand, &d)
                .matches(|cost| cost <= 5)
        });
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&USE_OPTION_GATE, |ctx| {
        let sources: Vec<_> = cands.iter().map(|(source, _)| source.clone()).collect();
        let Some(&SelectedSource::Hand(index)) = ctx
            .choose_card_sources_prompt(&sources, (1, 1), &USE_OPTION_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let source = OptionUseSource::Hand(index);
        Ok(Outcome::Sequence(vec![Op::UseOptionFree {
            player: ctx.controller,
            source,
            payment: Payment::WithoutPaying,
            used_to_security: false,
            waive_color: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn on_option_used_play(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::OptionUsed { player, facts, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if *player != ctx.controller {
        return Ok(Outcome::Nothing); // "you use"
    }
    // "cost of 2 or more" = the current use cost at declaration.
    if facts.use_cost().absent_or(|c| c < 2) {
        return Ok(Outcome::Nothing);
    }
    // Candidates from THIS Digimon's digivolution cards (`stack[..top]`).
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    let cands: Vec<(usize, CardId)> = inst
        .under_cards_with_ids(ctx.registry)
        .filter(|(_, _source_id, d)| play_candidate(*d))
        .map(|(i, source_id, _d)| (i, source_id.to_string()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let locations: Vec<_> = cands
            .iter()
            .map(|(position, _)| (me.clone(), *position))
            .collect();
        let Some(selected) = ctx
            .for_play(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_locations_prompt(&locations, (1, 1), &PLAY_PICK),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };

        Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsDigimon {
            card: selected,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-030",
    name: "クズハモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    also_having: &["サクヤモン"],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::SHAMAN],
    effect_texts: &[
        EffectText {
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
                "[When Digivolving] You may use an Option card with a cost of 5 or less in your hand without paying the cost.",
                "【進化時】自分の手札から使用コスト5以下のオプションカード1枚をコストを支払わずに使用できる。",
                "【進化時】從我方手牌中1張消耗值5以下的行動卡不需耗費消耗值即可使用。",
                "【进化时】可以从我方的手牌中，不支付费用使用1张费用不高于5的选项卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】［每回合1次］",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When you use an Option card with a cost of 2 or more, you may play 1 [Taomon] or 1 level 4 or lower yellow or blue Digimon card from this Digimon's digivolution cards without paying the cost.",
                "【自分のターン】[ターンに1回]自分が使用コスト2以上のオプションカードを使用したとき、このデジモンの進化元から「タオモン」か黄か青のLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【我方回合】［每回合1次］我方使用消耗值2以上的行動卡時，從此數碼寶貝的進化元中，1張「祭師獸」或黃色或藍色Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【我方的回合】［每回合1次］当我方使用费用为2或更高的选项卡牌时，可以从此数码宝贝的进化源中，不支付费用登场1张“道士兽”，或1张等级不高于Lv.4的黄色或蓝色数码宝贝卡牌。",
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
                run: |ctx| when_digivolving_use_option(ctx),
            },
        ),
        Effect::new(
            When::WhenOptionUsed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_option_used_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "タオモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A cost-3 yellow Option whose [Main] does nothing (the free-use / trigger source).
    static OPT3: CardDef = CardDef {
        number: "T-OPT3",
        name: "Bigoption",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| Ok(crate::OutcomeData::Nothing),
        })],
        ..CardDef::EMPTY
    };
    // A Lv.4 yellow Digimon (a play_candidate as a digivolution card).
    static LV4: CardDef = CardDef {
        number: "T-LV4",
        name: "ヨウコモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn also_having_sakuyamon_contains() {
        assert!(
            crate::test_name_contains(&CARD, "サクヤモン"),
            "w/[Sakuyamon] in name references match"
        );
        assert!(
            !crate::test_name_is(&CARD, "サクヤモン"),
            "\u{a7}2-3-4-4: not a card WITH THE NAME [Sakuyamon]"
        );
        assert!(
            crate::test_name_is(&CARD, "クズハモン"),
            "keeps its printed name"
        );
    }

    // [When Digivolving]: digivolve into Kuzuhamon and use a cost-3 Option from hand for free.
    #[test]
    fn digivolve_uses_option_free() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPT3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-SRC5"])); // Lv.5 yellow/blue source
        g.players[0].hand = vec!["EX4-030".into(), "T-OPT3".into()];
        g.players[0].deck = vec!["T-SRC5".into()];
        let mut e = Engine::new(g, &reg);
        let before = e.committed().memory;
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    e.answer_choice(Answer::Bool(label.as_ref() == Some(&USE_OPTION_GATE)))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the Option
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        // Digivolve into Kuzuhamon paid 3 (10 → 7); the Option was used WITHOUT paying its cost.
        assert_eq!(
            c.memory,
            before - 3,
            "only the digivolve cost 3 was paid (Option used free)"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-OPT3".to_string()),
            "the Option was used (trashed)"
        );
    }

    // [Your Turn][OPT]: using a cost-3 Option plays a Lv.4 yellow/blue Digimon from the digivolution
    // cards for free.
    #[test]
    fn option_used_plays_from_digivolution() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPT3, &LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        // Kuzuhamon over a Lv.4 yellow/blue Digimon (the under-card to play out).
        g.players[0].battle.push(inst(1, &["T-LV4", "EX4-030"]));
        g.players[0].hand = vec!["T-OPT3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    e.answer_choice(Answer::Bool(label.as_ref() == Some(&PLAY_GATE)))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-LV4".to_string()]),
            "the Lv.4 yellow/blue Digimon was played from the digivolution cards"
        );
    }
}
