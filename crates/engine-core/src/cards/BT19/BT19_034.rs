//! BT19-034 Kyubimon（キュウビモン） — Digimon / Yellow / Lv.4 / DP 5000 / play 5 / Champion / Data /
//!   [Mysterious Beast].
//! Digivolve: Yellow Lv.3: Cost 2.
//! [Effect] [When Digivolving] If you have 1 or fewer Tamers, you may play 1 [Rika Nonaka] from your
//!   hand without paying the cost.
//! [Inherited] [Your Turn] [Once Per Turn] When you use Option cards with a use cost of 2 or more, 1
//!   of your opponent's Digimon gets -2000 DP for the turn.
//! [Security] (none)
//! Q&A (shared OptionUsed family Q5464-Q5468): the "when you use an Option" trigger activates AFTER
//!   the used Option's [Main] resolves, only on an actual USE (a [Security]/not-used activation does
//!   not count); the "use cost of 2 or more" reads the Option's ORIGINAL/printed use cost (a
//!   reduced/free use still triggers — Q5466-Q5468).
//!
//! - effect[0] `[When Digivolving]`: gated on "If you have 1 or fewer Tamers" (the controller's
//!   battle-area Tamer count ≤ 1), then a single optional "you may play 1 [Rika Nonaka] from hand
//!   free" (labeled yes/no gate → mandatory pick; ST17-09 order). Empty candidates ⇒ skipped.
//! - inherited `[Your Turn][Once Per Turn]` (`When::WhenOptionUsed`): when YOU use an Option with a
//!   printed use cost ≥2, 1 opponent Digimon gets -2000 DP for the turn (empty board ⇒ skip).

use crate::card_query::catalog::bt19_034 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_034::OPTION_DEBUFF;
use crate::decision::prompt::catalog::bt19_034::PLAY_RIKA_GATE;
use crate::decision::prompt::catalog::bt19_034::PLAY_RIKA_PICK;

/// The controller's battle-area Tamer count (§4-10 "have … in play").
fn tamer_count(ctx: &Ctx) -> usize {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .count()
}

// [When Digivolving]: if you have ≤1 Tamer, you may play 1 [Rika Nonaka] from hand for free.
fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    if tamer_count(ctx) > 1 {
        return Ok(Outcome::Nothing); // "If you have 1 or fewer Tamers"
    }
    let p = ctx.controller;
    let cands: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| query::NAME_EXACT_1.matches(&d))
        })
        .map(|(i, _)| i)
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_RIKA_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&pos) = ctx
            .for_play(
                p,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_RIKA_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&index) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone: Zone::Hand,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

// Inherited [Your Turn][Once Per Turn] (When::WhenOptionUsed): when YOU use an Option with a printed
// use cost ≥2, 1 opponent Digimon gets -2000 DP for the turn.
fn inherited_option_used_debuff(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::OptionUsed { player, facts, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if *player != ctx.controller {
        return Ok(Outcome::Nothing); // "when YOU use"
    }
    // Q5466-Q5468: read the used card's ORIGINAL/printed use cost, not the reduced pay amount.
    if !facts.use_cost().at_least(2) {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &OPTION_DEBUFF)? {
            Some(t) => Outcome::Sequence(vec![Op::ModifyDp {
                iid: t,
                delta: -2000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT19-034",
    name: "キュウビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MYSTERIOUS_BEAST],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When you use Option cards with a use cost of 2 or more, 1 of your opponent's Digimon gets -2000 DP for the turn.",
                "【自分のターン】[ターンに1回]自分が使用コスト2以上のオプションカードを使用したとき、ターン終了まで、相手のデジモン1体をDP-2000。",
                "【我方回合】［每回合1次］我方使用消耗值2以上的行動卡時，在回合結束前，對方1隻數碼寶貝的DP值-2000。",
                "【我方的回合】[每回合1次]当我方使用费用为2或更高的选项卡牌时，直到回合结束为止，对方1只数码宝贝的DP-2000。",
            ),
        },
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
                "[When Digivolving] If you have 1 or fewer Tamers, you may play 1 [Rika Nonaka] from your hand without paying the cost.",
                "【進化時】自分のテイマーが1体以下なら、自分の手札から、「牧野留姫」1枚をコストを支払わずに登場できる。",
                "【進化時】若我方馴獸師在1隻以下，從我方手牌中，「牧野留姫」1張不需耗費消耗值即可登場。",
                "【进化时】若我方场上存在的驯兽师不多于1张，则可以从我方的手牌中，不支付费用登场1张“牧野留姫”。",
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
        Effect::new(
            When::WhenOptionUsed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_option_used_debuff(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RENA: CardDef = CardDef {
        number: "T-REN",
        name: "レナモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RIKA: CardDef = CardDef {
        number: "T-RIKA",
        name: "牧野留姫",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A cost-2 Option ([Main] draws 1) — the inherited-box trigger source (Yellow, so a buried
    // Kyubimon's Yellow top meets the §4-22 colour requirement).
    static OPT2: CardDef = CardDef {
        number: "T-OPT2",
        name: "Bigopt",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    // A cost-1 Option — below the ≥2 threshold.
    static OPT1: CardDef = CardDef {
        number: "T-OPT1",
        name: "Smallopt",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(1),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] with ≤1 Tamer: yes → play [Rika Nonaka] from hand for free.
    #[test]
    fn plays_rika_free_with_at_most_one_tamer() {
        let reg = Registry::new(vec![&CARD, &RENA, &RIKA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-REN"])); // Lv.3 source
        g.players[0].hand = vec!["BT19-034".into(), "T-RIKA".into()];
        g.players[0].deck = vec!["T-REN".into(); 2]; // §8-1-3 draw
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
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-RIKA")),
            "Rika played for free"
        );
        assert_eq!(
            c.memory,
            5 - 2,
            "only the digivolve cost 2 was paid; the Rika play was free"
        );
    }

    // [When Digivolving] with 2 Tamers already in play: the gate is never offered.
    #[test]
    fn no_offer_with_two_tamers() {
        let reg = Registry::new(vec![&CARD, &RENA, &RIKA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-REN"]));
        g.players[0].battle.push(inst(2, &["T-RIKA"]));
        g.players[0].battle.push(inst(3, &["T-RIKA"])); // 2 Tamers → "1 or fewer" fails
        g.players[0].hand = vec!["BT19-034".into(), "T-RIKA".into()];
        g.players[0].deck = vec!["T-REN".into(); 2];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(
            r,
            StepResult::Idle,
            "no gate offered → digivolve resolves directly"
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-RIKA"),
            "the hand Rika stayed"
        );
    }

    // inherited [Your Turn][OPT]: using a cost-2 Option → 1 opp Digimon gets -2000 DP.
    #[test]
    fn inherited_debuff_on_cost2_option() {
        let reg = Registry::new(vec![&CARD, &OPT2, &OPP, &RENA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        // Kyubimon buried under a Yellow Digimon (top) so its inherited box is live + colour met.
        g.players[0].battle.push(inst(1, &["BT19-034", "T-REN"]));
        g.players[0].hand = vec!["T-OPT2".into()];
        g.players[0].deck = vec!["T-REN".into(); 3];
        g.players[1].battle.push(inst(9, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 9),
            3000,
            "5000 - 2000 from the inherited [When you use an Option ≥2]"
        );
    }

    // inherited box does NOT fire for a cost-1 Option.
    #[test]
    fn inherited_no_fire_below_cost2() {
        let reg = Registry::new(vec![&CARD, &RENA, &OPT1, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT19-034", "T-REN"]));
        g.players[0].hand = vec!["T-OPT1".into()];
        g.players[0].deck = vec!["T-REN".into(); 3];
        g.players[1].battle.push(inst(9, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 9),
            5000,
            "no debuff for a cost-1 Option"
        );
    }
}
