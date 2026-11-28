//! BT12-038 GeoGreymon（ジオグレイモン） — Yellow/Red Digimon, Lv.4, DP 5000, play cost 5, Champion, [Dinosaur],
//! Vaccine.
//! Digivolve: Yellow/Red Lv.3: Cost 3.
//! Effect: [Special Digivolution Condition] [Digivolve] 2 from Lv.3 w/[Agumon] in name and [Dinosaur]
//!           trait
//!         [When Digivolving] If you don't have [Marcus Damon] in play, you may play 1 [Marcus Damon]
//!           from your hand without paying the cost.
//! Inherited: [Your Turn][Once Per Turn] When one of your yellow or red Tamers becomes suspended, 1 of
//!            your opponent's Digimon gets -2000 DP for the turn.
//! Security: (none)
//!
//! - digivolve: the printed Yellow/Red Lv.3 cost-3 line PLUS the special line `[Digivolve] 2 from
//!   Lv.3 w/[Agumon] in name and [Dinosaur] trait` — `DigivolveReq { level: Some(3), cost: 2, name:
//!   Some("アグモン") (contains, §2-3-1-3), traits: &["恐竜型"] }` (the source must satisfy ALL of
//!   level/name/trait).
//! - effect[1] `[When Digivolving]`: a single optional "you may play" — gated yes/no FIRST (only
//!   offered when you have NO [Marcus Damon] in play AND a [Marcus Damon] sits in hand), then a free
//!   §7-1 play from hand (`Op::PlayCardFromZone{ free: true }` — a Tamer enters as a Tamer).
//! - inherited box: identical to BT12-034's (`When::WhenSuspended`, M-E broadcast) — on YOUR turn,
//!   when a yellow-or-red Tamer of yours becomes suspended → 1 opp Digimon -2000 DP. `[Once Per Turn]`.

use crate::card_query::catalog::bt12_038 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_038::DEBUFF_PROMPT;
use crate::decision::prompt::catalog::bt12_038::PLAY_MARCUS_GATE;

fn controls_marcus(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        top_card_def(ctx.game, ctx.registry, i.iid())
            .is_some_and(|d| d.matches_name(&query::NAME_EXACT_1))
    })
}

fn when_digivolving_play_marcus(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // "If you don't have [Marcus Damon] in play" — branch closed when one is already in play.
    if controls_marcus(ctx) {
        return Ok(Outcome::Nothing);
    }
    let marcus_in_hand: Vec<usize> = ctx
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
    // Single optional "you may": labeled yes/no gate FIRST (skipped when no candidate), then the play.
    if marcus_in_hand.is_empty() {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&PLAY_MARCUS_GATE)? {
        return Ok(Outcome::Nothing);
    }
    let Some(&index) = marcus_in_hand.first() else {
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
}

fn inherited_tamer_suspended_debuff(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| {
        m.owner == ctx.controller
            && m.facts.is_tamer
            && (m.facts.colors.contains(&Color::Red) || m.facts.colors.contains(&Color::Yellow))
    }) {
        return Ok(Outcome::Nothing);
    }
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PROMPT)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -2000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-038",
    name: "ジオグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 2 from Lv.3 w/[Agumon] in name and [Dinosaur] trait
        DigivolveReq {
            level: Some(3),
            cost: 2,
            name: Some("アグモン"),
            traits: &["恐竜型"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DINOSAUR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] If you don't have [Marcus Damon] in play, you may play 1 [Marcus Damon] from your hand without paying the cost.",
                "【進化時】自分の「大門大」がいないとき、自分の手札から、「大門大」1枚をコストを支払わずに登場できる。",
                "【進化時】場上不存在我方的「大門大」時，從我方手牌中，1張「大門大」不需耗費消耗值即可登場。",
                "【进化时】当我方的场上不存在“大门大”时，可以从我方的手牌中，不支付费用登场1张“大门大”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When one of your yellow or red Tamers becomes suspended, 1 of your opponent's Digimon gets -2000 DP for the turn.",
                "【自分のターン】[ターンに1回]黄か赤の自分のテイマーがレストしたとき、このターンの間、相手のデジモン1体をDP-2000。",
                "【我方回合】［每回合1次］我方黃色或紅色馴獸師休息時，在這個回合，對方1隻數碼寶貝的DP值-2000。",
                "【我方的回合】[每回合1次]当我方的黄色或红色驯兽师转换为休息状态时，本回合中，对方1只数码宝贝的DP-2000。",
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
                run: |ctx| when_digivolving_play_marcus(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_tamer_suspended_debuff(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static AGUMON_DINO: CardDef = CardDef {
        number: "T-AGD",
        name: "アグモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DINOSAUR],
        ..CardDef::EMPTY
    };
    static MARCUS: CardDef = CardDef {
        number: "T-MARC",
        name: "大門大",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn special_digivolve_line_present() {
        // The special line: from Lv.3 w/[Agumon] in name AND [Dinosaur] trait, cost 2.
        let special = CARD
            .digivolve
            .iter()
            .find(|r| r.name == Some("アグモン"))
            .expect("special line");
        assert_eq!(special.level, Some(3));
        assert_eq!(special.cost, 2);
        assert_eq!(special.traits, &["恐竜型"]);
    }

    // [When Digivolving]: no [Marcus Damon] in play + one in hand → free-play it.
    #[test]
    fn when_digivolving_plays_marcus_free() {
        let reg = Registry::new(vec![&CARD, &AGUMON_DINO, &MARCUS]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        // Agumon (Lv.3, Dinosaur) on the field to digivolve from, plus GeoGreymon + Marcus in hand.
        g.players[0].battle.push(inst(1, &["T-AGD"]));
        g.players[0].hand = vec!["BT12-038".into(), "T-MARC".into()];
        g.players[0].deck = vec!["T-AGD".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            // AGUMON_DINO now satisfies both the split colour line and the special
            // Agumon/Dinosaur line — pick either (index 0); this test doesn't check the exact
            // cost paid.
            r = match e.decision().map(|d| &d.kind) {
                Some(DecisionKind::ChooseMode { .. }) => e.answer_choice(Answer::Number(0)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-MARC")),
            "Marcus Damon was played for free"
        );
    }

    // [When Digivolving]: a [Marcus Damon] already in play → branch closed (no play).
    #[test]
    fn when_digivolving_no_play_when_marcus_in_play() {
        let reg = Registry::new(vec![&CARD, &AGUMON_DINO, &MARCUS]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-AGD"]));
        g.players[0].battle.push(inst(2, &["T-MARC"])); // Marcus already in play
        g.players[0].hand = vec!["BT12-038".into(), "T-MARC".into()];
        g.players[0].deck = vec!["T-AGD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        // Marcus is still in hand (only the one already-in-play copy on the field).
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-MARC"),
            "the hand Marcus was NOT played (branch closed)"
        );
    }

    // effect[1] inherited [Your Turn][OPT]: suspending a yellow/red Tamer gives 1 opp Digimon -2000 DP.
    #[test]
    fn inherited_tamer_suspend_debuffs_opp() {
        static YELLOW_TAMER: CardDef = CardDef {
            number: "T-YT",
            name: "YellowTamer",
            card_type: CardType::Tamer,
            colors: &[Color::Yellow],
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        static SUSPENDER: CardDef = CardDef {
            number: "T-SUSP",
            name: "Suspmon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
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
                        let f = crate::FilterData::your_digimon().card_type(None);
                        let t = ctx.pick_digimon(f, false)?;
                        Ok(match t {
                            Some(iid) => {
                                crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                                    iid: ctx.game.test_reference(iid),
                                }])
                            }
                            None => crate::OutcomeData::Nothing,
                        })
                    },
                },
            )],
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
        let reg = Registry::new(vec![&CARD, &YELLOW_TAMER, &SUSPENDER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        // GeoGreymon buried under a top (the inherited box needs it NOT be its own top).
        g.players[0].battle.push(inst(1, &["BT12-038", "T-OPP"]));
        g.players[0].battle.push(inst(2, &["T-YT"])); // yellow Tamer to suspend
        g.players[0].battle.push(inst(3, &["T-SUSP"])); // suspender
        g.players[1].battle.push(inst(4, &["T-OPP"])); // opponent Digimon (5000)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let opts: Vec<crate::Iid> = e
                .decision()
                .and_then(|d| match d.kind.selection_kind() {
                    DecisionKind::ChooseDigimon { options, .. } => Some(options.clone()),
                    _ => None,
                })
                .unwrap_or_default();
            r = if opts.contains(&2) {
                e.answer_choice(Answer::Iids(vec![2]))
            } else if opts.contains(&4) {
                e.answer_choice(Answer::Iids(vec![4]))
            } else if !opts.is_empty() {
                e.answer_choice(Answer::Iids(opts.into_iter().take(1).collect()))
            } else {
                e.answer_choice(Answer::Bool(true))
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 4),
            3000,
            "opponent Digimon 5000 - 2000 = 3000 for the turn"
        );
    }

    // Regression: "one of your yellow or red Tamers" is the Tamer's CURRENT colour. A
    // printed-blue Tamer an effect made yellow (§2-2 gained colour, Q1728) IS a yellow Tamer — the
    // -2000 fires. (The printed read answered "blue" and did nothing.)
    #[test]
    fn inherited_fires_for_a_tamer_that_is_yellow_only_by_effect() {
        static BLUE_TAMER: CardDef = CardDef {
            number: "T-BT",
            name: "BlueTamer",
            card_type: CardType::Tamer,
            colors: &[Color::Blue],
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        static SUSPENDER: CardDef = CardDef {
            number: "T-SUSP",
            name: "Suspmon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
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
                        let f = crate::FilterData::your_digimon().card_type(None);
                        let t = ctx.pick_digimon(f, false)?;
                        Ok(match t {
                            Some(iid) => {
                                crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                                    iid: ctx.game.test_reference(iid),
                                }])
                            }
                            None => crate::OutcomeData::Nothing,
                        })
                    },
                },
            )],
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
        let reg = Registry::new(vec![&CARD, &BLUE_TAMER, &SUSPENDER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT12-038", "T-OPP"]));
        let mut tamer = inst(2, &["T-BT"]); // printed BLUE
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Yellow),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        g.players[0].battle.push(inst(3, &["T-SUSP"]));
        g.players[1].battle.push(inst(4, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 3 },
            &[Answer::Iids(vec![2]), Answer::Iids(vec![4])],
        );
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 4),
            3000,
            "the Tamer is yellow NOW ⇒ 5000 − 2000"
        );
    }
}
