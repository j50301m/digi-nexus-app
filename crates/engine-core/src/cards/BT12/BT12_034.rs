//! BT12-034 Agumon（アグモン） — Yellow/Red Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Dinosaur], Vaccine.
//! Digivolve: Yellow/Red Lv.2: Cost 1.
//! Effect: [Special Digivolution Condition] [Digivolve] 0 from Koromon
//!         [On Play] Reveal the top 4 cards of your deck. Add 1 Digimon card with [Greymon] in its
//!           name and 1 [Marcus Damon] among them to your hand. Place the rest at the bottom of your
//!           deck in any order.
//! Inherited: [Your Turn][Once Per Turn] When one of your yellow or red Tamers becomes suspended, 1
//!            of your opponent's Digimon gets -2000 DP for the turn.
//! Security: (none)
//!
//! - effect[1] `[On Play]`: reveal top 4, add 1 [Greymon]-name Digimon AND 1 [Marcus Damon] (Q2169/
//!   Q2170 — you MUST add as many as possible: either clause alone still adds, but if both exist you
//!   take both), rest to deck bottom (the owned reveal batch, two sequential single-group picks — BT11-023
//!   idiom).
//!
//! References: Q2965, §2-3-1.

use crate::card_query::catalog::bt12_034 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt12_034::GROUP_GREYMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt12_034::GROUP_MARCUS;

use crate::decision::prompt::catalog::bt12_034::ADD_GREYMON_PROMPT;
use crate::decision::prompt::catalog::bt12_034::ADD_MARCUS_PROMPT;
use crate::decision::prompt::catalog::bt12_034::DEBUFF_PROMPT;

fn greymon_digimon(d: &impl CardFacts) -> bool {
    d.is_digimon_card() && d.matches_name(&query::NAME_CONTAINS_GREYMON)
}
fn marcus(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_2)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        4,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let offsets_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            // ONE window: "add 1 [Greymon]-name Digimon and 1 [Marcus Damon]" (each mandatory
            // when a candidate exists, Q2170) — "two distinct cards" is the window's unconditional
            // cross-role exclusion.
            let grey_offsets = offsets_where(&greymon_digimon);
            let marcus_offsets = offsets_where(&marcus);
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: ADD_GREYMON_PROMPT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_GREYMON.clone()),
                            eligible: grey_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_MARCUS_PROMPT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_MARCUS.clone()),
                            eligible: marcus_offsets,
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
    number: "BT12-034",
    name: "アグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 0 from Koromon
        DigivolveReq {
            cost: 0,
            name_exact: Some("コロモン"),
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
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 4 cards of your deck. Add 1 Digimon card with [Greymon] in its name and 1 [Marcus Damon] among them to your hand. Place the rest at the bottom of your deck in any order.",
                "【登場時】自分のデッキの上から4枚オープンする。その中の名称に「グレイモン」を含むデジモンカードと「大門大」1枚ずつを手札に加える。残りは好きな順番でデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開4張卡片。將其中名稱包含「暴龍獸」的數碼寶貝卡和「大門大」各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【登场时】翻开我方卡组最上方的4张卡牌。将其中1张名称中包含“暴龙兽”的数码宝贝卡牌和1张“大门大”加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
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

    static GREYMON: CardDef = CardDef {
        number: "T-GREY",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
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
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static YELLOW_TAMER: CardDef = CardDef {
        number: "T-YT",
        name: "YellowTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A [Main] suspender to drive the M-E broadcast.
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
    static YELLOW_L2: CardDef = CardDef {
        number: "T-Y2",
        name: "Yellow2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static RED_L2: CardDef = CardDef {
        number: "T-R2",
        name: "Red2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static BLUE_L2: CardDef = CardDef {
        number: "T-B2",
        name: "Blue2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // (Q2965): a colour list in ONE requirement slot is an OR, so a mono-yellow Lv.2 OR a
    // mono-red Lv.2 source EACH satisfy the printed line on their own; a mono-blue Lv.2 source does
    // not (and doesn't match the [Koromon] special line either).
    #[test]
    fn multi_color_digivolve_is_an_or_either_colour_alone_qualifies() {
        let reg = Registry::new(vec![&CARD, &YELLOW_L2, &RED_L2, &BLUE_L2]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-Y2"], false));
        g.players[0].battle.push(inst(2, &["T-R2"], false));
        g.players[0].battle.push(inst(3, &["T-B2"], false));
        g.players[0].hand = vec!["BT12-034".into()];
        let sim = crate::sim::Reader::new(&g, &reg);
        assert!(
            sim.can_digivolve(0, 0, 1),
            "yellow-only Lv.2 source qualifies on its own (OR, Q2965)"
        );
        assert!(
            sim.can_digivolve(0, 0, 2),
            "red-only Lv.2 source qualifies on its own (OR, Q2965)"
        );
        assert!(
            !sim.can_digivolve(0, 0, 3),
            "a source with neither yellow nor red does not qualify"
        );
    }

    // Splitting the printed dual-colour line into two same-cost single-colour lines
    // must NOT add a player-facing prompt. A source that is BOTH yellow AND red matches both split
    // lines (cost 1 each) — `sim/digivolve.rs` dedups by DISTINCT cost, so a single-element cost
    // set auto-resolves (`ask_digivolve_cost`'s `n <= 1` branch) with no `ChooseMode` decision.
    #[test]
    fn splitting_same_cost_lines_does_not_add_a_prompt() {
        static YELLOW_RED_L2: CardDef = CardDef {
            number: "T-YR2",
            name: "YellowRed2mon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow, Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &YELLOW_RED_L2]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-YR2"], false));
        g.players[0].hand = vec!["BT12-034".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(
            r,
            StepResult::Idle,
            "a dual-colour source matching both same-cost split lines must resolve without asking \
             which line to use"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack_top().cloned()),
            Some(Some("BT12-034".to_string())),
            "the digivolve actually happened"
        );
    }

    // [On Play]: reveal 4 = Greymon + Marcus + 2 fillers → add both, rest to deck bottom.
    #[test]
    fn on_play_adds_greymon_and_marcus() {
        let reg = Registry::new(vec![&CARD, &GREYMON, &MARCUS, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT12-034".into()];
        // tail = top: Greymon (o0), Marcus (o1), filler, filler.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-MARC".into(),
            "T-GREY".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    resume_with_reveal_order(&mut e, greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    resume_with_reveal_order(&mut e, Answer::Number(options.len() as i32))
                }
                _ => resume_with_reveal_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-GREY".to_string()),
            "Greymon added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-MARC".to_string()),
            "Marcus added"
        );
        assert!(
            c.players[0]
                .deck
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "the rest to deck bottom"
        );
    }

    // inherited [Your Turn][OPT]: suspending a yellow Tamer gives 1 opp Digimon -2000 DP.
    #[test]
    fn inherited_tamer_suspend_debuffs_opp() {
        let reg = Registry::new(vec![&CARD, &YELLOW_TAMER, &SUSPENDER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        // iid 1 = a carrier over a buried Agumon (the inherited box source). The buried Agumon is
        // stack[0]; the active top is T-OPP (stack.last()), so the inherited box is live.
        g.players[0]
            .battle
            .push(inst(1, &["BT12-034", "T-OPP"], false));
        g.players[0].battle.push(inst(2, &["T-YT"], false)); // yellow Tamer to suspend
        g.players[0].battle.push(inst(3, &["T-SUSP"], false)); // suspender
        g.players[1].battle.push(inst(4, &["T-OPP"], false)); // opponent Digimon (5000)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            // first pick: suspend the yellow Tamer (iid 2); second pick: debuff target (iid 4).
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
    // printed-blue Tamer an effect made red (§2-2 gained colour, Q1728) IS a red Tamer — the
    // -2000 fires. (The printed read answered "blue" and did nothing.)
    #[test]
    fn inherited_fires_for_a_tamer_that_is_red_only_by_effect() {
        static BLUE_TAMER: CardDef = CardDef {
            number: "T-BT",
            name: "BlueTamer",
            card_type: CardType::Tamer,
            colors: &[Color::Blue],
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLUE_TAMER, &SUSPENDER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT12-034", "T-OPP"], false));
        let mut tamer = inst(2, &["T-BT"], false); // printed BLUE
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Red),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        g.players[0].battle.push(inst(3, &["T-SUSP"], false));
        g.players[1].battle.push(inst(4, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 3 },
            &[Answer::Iids(vec![2]), Answer::Iids(vec![4])],
        );
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 4),
            3000,
            "the Tamer is red NOW ⇒ 5000 − 2000"
        );
    }
}
