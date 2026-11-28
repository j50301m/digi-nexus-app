//! BT17-027 MetalGarurumon（メタルガルルモン） — Digimon / Blue / Lv.6 / DP 11000 / play 11 / digivolve Blue 3 from
//!   Lv.5 / Mega / Data / [Cyborg].
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.5 w/[Garurumon] in name: Cost 3
//!         When this card would be played, if you have a Tamer with [Matt Ishida] in its name,
//!           reduce the play cost by 3.
//!         [On Play] [When Digivolving] Activate 1 of the effects below:
//!         ・1 of your opponent's Digimon or Tamers can't suspend until the end of their turn.
//!         ・1 of your [Agumon] may digivolve into [WarGreymon] in the hand, ignoring its
//!           digivolution requirements and without paying the cost.
//! Inherited: [When Attacking] [Once Per Turn] If this Digimon has [Omnimon] in its name, unsuspend it.
//! Security: (none)
//! Q&A: Q2773 — you MAY pick the "[Agumon] → [WarGreymon]" mode even with no [Agumon]; the chosen
//!   effect activates but does nothing (a legal pick of an empty-target mode).

use crate::card_query::catalog::bt17_027 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_027::AGUMON_SOURCE_PICK;
use crate::decision::prompt::catalog::bt17_027::CANT_SUSPEND_PICK;
use crate::decision::prompt::catalog::bt17_027::MODE_AGUMON_TO_WARGREYMON;
use crate::decision::prompt::catalog::bt17_027::MODE_CANT_SUSPEND;
use crate::decision::prompt::catalog::bt17_027::MODE_PROMPT;
use crate::decision::prompt::catalog::bt17_027::WARGREYMON_PICK;

/// "a Tamer with [Matt Ishida] in its name" in the controller's battle area.
fn controls_matt(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        top_card_def(ctx.game, ctx.registry, i.iid())
            .is_some_and(|d| d.is_tamer() && d.matches_name(&query::NAME_CONTAINS_1))
    })
}

// When this card would be played: if you have a [Matt Ishida] Tamer, reduce the play cost by 3.
fn would_be_played(ctx: &Ctx) -> RunResult {
    let Some((player, card)) = ctx.event.single_play() else {
        return Ok(Outcome::Nothing);
    };
    if *player != ctx.controller || card.as_str() != "BT17-027" {
        return Ok(Outcome::Nothing);
    }
    if !controls_matt(ctx) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReducePlayCost(3)))
}

/// Opponent Digimon OR Tamer field instances.
fn opp_digimon_or_tamer() -> Filter {
    Filter::opponent_digimon().digimon_or_tamer()
}

// [On Play] [When Digivolving]: choose 1 of the two modes.
fn on_play_or_digivolve(ctx: &Ctx) -> RunResult {
    match ctx.pick_mode_prompt(
        &[&MODE_CANT_SUSPEND, &MODE_AGUMON_TO_WARGREYMON],
        &MODE_PROMPT,
    )? {
        0 => {
            // 1 opp Digimon/Tamer can't suspend until the end of their turn.
            let Some(target) =
                ctx.pick_digimon_prompt(opp_digimon_or_tamer(), false, &CANT_SUSPEND_PICK)?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Restrict {
                iid: target,
                restriction: Restriction::Suspend,
                duration: until_their_turn_end(ctx),
            }]))
        }
        _ => {
            // 1 of your [Agumon] digivolves into [WarGreymon] in hand, ignoring reqs + free.
            // Q2773: the mode is activatable with no [Agumon]; it then does nothing.
            let agumon: Vec<Iid> = ctx
                .all_digimons(Filter::your_digimon())
                .into_iter()
                .filter(|iid| {
                    ctx.matches_name(iid, &query::NAME_EXACT_AGUMON)
                        && !ctx
                            .effect_digivolve_candidates(
                                iid,
                                CardZone::Hand,
                                &crate::effect_evolution::catalog::bt17_027::IGNORE_ALL.mode(),
                                LineScope::PrintedRequirements,
                                None,
                                &|d| query::NAME_EXACT_WARGREYMON.matches(&d),
                            )
                            .is_empty()
                })
                .collect();
            if agumon.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(source) = ctx
                .pick_from_iids_prompt(agumon, 1, 1, &AGUMON_SOURCE_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            let wargreymon = ctx.effect_digivolve_candidates(
                &source,
                CardZone::Hand,
                &crate::effect_evolution::catalog::bt17_027::IGNORE_ALL.mode(),
                LineScope::PrintedRequirements,
                None,
                &|d| query::NAME_EXACT_WARGREYMON.matches(&d),
            );
            if wargreymon.is_empty() {
                return Ok(Outcome::Nothing); // no [WarGreymon] in hand → nothing happens
            }
            let opts: Vec<CardId> = wargreymon
                .iter()
                .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                .collect();
            let Some(&pos) = ctx
                .pick_from_cards_prompt(opts, 1, 1, &WARGREYMON_PICK)?
                .first()
            else {
                return Ok(Outcome::Nothing);
            };
            let Some(&hand_index) = wargreymon.get(pos) else {
                return Ok(Outcome::Nothing);
            };
            // `Op::EffectDigivolveFromHand { payment: Payment::WithoutPaying }` digivolves ignoring requirements, for free (A7 shape).
            Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
                controller: ctx.controller,
                target: source,
                hand_index,
                payment: Payment::WithoutPaying,
                requirements: crate::effect_evolution::catalog::bt17_027::IGNORE_ALL.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }]))
        }
    }
}

// Inherited [When Attacking][Once Per Turn]: if this Digimon has [Omnimon] in its name, unsuspend it.
fn inherited_omnimon_unsuspend(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.matches_name(&me, &query::NAME_CONTAINS_OMNIMON) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-027",
    name: "メタルガルルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Garurumon] in name: Cost 3 (name-contains).
        DigivolveReq {
            level: Some(5),
            cost: 3,
            name: Some("ガルルモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] If this Digimon has [Omnimon] in its name, unsuspend it.",
                "【アタック時】[ターンに1回]このデジモンが名称に「オメガモン」を含むなら、このデジモンをアクティブにする。",
                "【攻擊時】［每回合1次］若此數碼寶貝的名稱包含「奧米加獸」，將此數碼寶貝置為活動狀態。",
                "【攻击时】[每回合1次]若此数码宝贝的名称中包含“奥米加兽”，则将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Activate 1 of the effects below:・1 of your opponent's Digimon or Tamers can't suspend until the end of their turn.・1 of your [Agumon] may digivolve into [WarGreymon] in the hand, ignoring its digivolution requirements and without paying the cost.",
                "【登場時】【進化時】以下の効果から1つを発揮する。・相手のターン終了まで、相手のデジモン/テイマー1体はレストできない。・自分の「アグモン」1体を手札の「ウォーグレイモン」に進化条件を無視してコストを支払わずに進化できる。",
                "【登場時】【進化時】發揮以下其中1種効果。・在對方回合結束前，對方1隻數碼寶貝/馴獸師無法休息。・我方1隻「亞古獸」可無視進化條件，不需耗費消耗值即可進化成手牌中的「戰鬥暴龍獸」。",
                "【登场时】【进化时】选择以下的1个效果发动。\n·直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为休息状态。\n·可以将我方1只“亚古兽”无视进化条件且不支付费用进化成手牌中的“战斗暴龙兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played, if you have a Tamer with [Matt Ishida] in its name, reduce the play cost by 3.",
                "このカードが登場するとき、名称に「石田ヤマト」を含む自分のテイマーがいるなら、支払う登場コスト-3。",
                "這張卡片登場時，若場上存在我方名稱包含「石田大和」的馴獸師，耗費登場消耗值-3。",
                "当此卡牌将要登场时，若我方场上存在名称中包含“石田大和”的驯兽师，则需支付的登场费用-3。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::WouldBePlayed,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| would_be_played(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolve(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolve(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_omnimon_unsuspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GARURUMON: CardDef = CardDef {
        number: "T-GARU",
        name: "ガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static MATT: CardDef = CardDef {
        number: "T-MATT",
        name: "石田ヤマト",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static AGUMON: CardDef = CardDef {
        number: "T-AGU",
        name: "アグモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static WARGREYMON: CardDef = CardDef {
        number: "T-WARG",
        name: "ウォーグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static OPP_T: CardDef = CardDef {
        number: "T-OPPT",
        name: "Opptamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // WouldBePlayed: with a [Matt Ishida] Tamer in play, playing this from hand pays 11 - 3 = 8.
    #[test]
    fn matt_reduces_play_cost_by_3() {
        let reg = Registry::new(vec![&CARD, &MATT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 11;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-MATT"], false)); // a Matt Ishida Tamer
        g.players[0].hand = vec!["BT17-027".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            // The On Play mode pick — choose mode 0 (no targets → no-op), keep the cost assertion clean.
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(e.committed().memory, 11 - 8, "paid 11 - 3 = 8");
    }

    // [On Play] mode 0: 1 opponent Tamer can't suspend (Restriction::Suspend applied).
    #[test]
    fn mode_cant_suspend_opponent_tamer() {
        let reg = Registry::new(vec![&CARD, &OPP_T]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 11;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT17-027".into()];
        g.players[1].battle.push(inst(9, &["T-OPPT"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].battle[0]
                .buffs()
                .iter()
                .any(|b| b.kind == BuffKind::Restrict(Restriction::Suspend)),
            "the opponent Tamer can't suspend"
        );
    }

    // [On Play] mode 1: an [Agumon] digivolves into [WarGreymon] in hand for free, ignoring reqs
    // (the Agumon is RED Lv.3, WarGreymon's printed line is Red Lv.5 → only "ignore reqs" lets it).
    #[test]
    fn mode_agumon_to_wargreymon_free_ignoring_reqs() {
        let reg = Registry::new(vec![&CARD, &AGUMON, &WARGREYMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 11;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-AGU"], false)); // your Agumon
        g.players[0].hand = vec!["BT17-027".into(), "T-WARG".into()];
        g.players[0].deck = vec!["T-AGU".into(); 3]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-AGU".to_string(), "T-WARG".to_string()]),
            "the Agumon digivolved into WarGreymon (ignoring reqs, free)"
        );
        // Only the play cost (11) was paid — the digivolve was free.
        assert_eq!(
            c.memory,
            11 - 11,
            "only the play cost; the digivolve into WarGreymon was free"
        );
    }

    // Special digivolve line: a [Garurumon]-named Lv.5 source digivolves into this for cost 3.
    #[test]
    fn special_digivolve_garurumon_line_costs_3() {
        let reg = Registry::new(vec![&CARD, &GARURUMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-GARU"], false)); // Blue Lv.5 Garurumon source
        g.players[0].hand = vec!["BT17-027".into()];
        g.players[0].deck = vec!["T-GARU".into(); 3];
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
                DecisionKind::ChooseMode { labels, .. }
                    if labels.iter().any(|l| l.en.contains("can't suspend")) =>
                {
                    e.answer_choice(Answer::Number(0)) // the On Play/When Digi mode pick
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // digivolve-line pick
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let on_field = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            on_field.stack(),
            vec!["T-GARU", "BT17-027"],
            "digivolved onto the Garurumon"
        );
        assert_eq!(c.memory, 10 - 3, "the [Garurumon] special line cost 3");
    }

    // Inherited [When Attacking][OPT]: an [Omnimon]-named carrier unsuspends itself when attacking.
    #[test]
    fn inherited_omnimon_unsuspends_when_attacking() {
        static OMNI: CardDef = CardDef {
            number: "T-OMNI",
            name: "オメガモン",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(7),
            dp: CardNumber::new(15000),
            play_cost: CardNumber::new(15),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OMNI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 5;
        g.next_iid = 30;
        // Top = Omnimon (name has "Omnimon"), under = BT17-027 → its inherited box is live.
        g.players[0]
            .battle
            .push(inst(1, &["BT17-027", "T-OMNI"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        // It attacked (so it suspended), then the inherited box unsuspended it.
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("attacker")
                .suspended,
            "the [Omnimon] carrier unsuspended itself via the inherited box"
        );
    }

    // box2 [When Digivolving] mode 0 (same body as box1 [On Play]): via a real digivolve action, 1
    // opponent Tamer can't suspend — proving the Op is attributed to the DIGIVOLVE box, not the
    // On-Play one (`special_digivolve_garurumon_line_costs_3` above picks the same mode but with NO
    // target, so it never produces a traceable op).
    #[test]
    fn when_digivolving_mode_cant_suspend_opponent_tamer() {
        let reg = Registry::new(vec![&CARD, &GARURUMON, &OPP_T]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-GARU"], false));
        g.players[0].hand = vec!["BT17-027".into()];
        g.players[0].deck = vec!["T-GARU".into(); 3];
        g.players[1].battle.push(inst(9, &["T-OPPT"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Number(0), // the digivolve-line pick (only one line accepts a Blue Lv.5)
                Answer::Number(0), // the On Play/When Digivolving mode pick: "can't suspend"
                Answer::Iids(vec![9]), // the opponent Tamer target
            ],
        );
        let c = e.committed();
        assert!(
            c.players[1].battle[0]
                .buffs()
                .iter()
                .any(|b| b.kind == BuffKind::Restrict(Restriction::Suspend)),
            "the opponent Tamer can't suspend"
        );
    }
}
