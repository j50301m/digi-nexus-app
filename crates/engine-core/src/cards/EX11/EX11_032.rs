//! EX11-032 GrandGalemon（グランゲイルモン） — Digimon / Green / Lv.5 / DP 8000 / play cost 8 / Ultimate / Data /
//!   [Bird Dragon]/[Vortex Warriors]/[LIBERATOR].
//! Digivolve: Green Lv.4: Cost 3.
//! [Effect]
//!   {Hand} [Main] If you have [Shoto Kazama], by placing 1 [Galemon] from your trash as your
//!     [Pteromon]'s bottom digivolution card, it digivolves into this card for a digivolution cost of
//!     3, ignoring digivolution requirements.
//!   [When Digivolving] You may suspend 1 Digimon. Then, you may play 1 3000 DP or lower green Digimon
//!     card with [Avian] or [Bird] in any of its traits from your hand without paying the cost. For
//!     each suspended Digimon, add 1000 to this effect's DP maximum.
//! [Inherited]
//!   [Your Turn] [Once Per Turn] When this Digimon wins a battle, this [Vortex Warriors] trait Digimon
//!     may unsuspend.
//! [Security] (none)
//! Q&A: Q5840 — the [When Digivolving] "suspend 1 Digimon" can be EITHER player's Digimon.
//!   Q5841/Q5842 — "when this Digimon wins a battle" triggers on ANY won battle, incl. vs a Security
//!   Digimon.
//!   Q5838: Pteromon's cost reduction applies. Q5839: this effect cannot combine with Training.
//!
//! References: Q5843, Q5844, Q5845, §14-2-1.

use crate::card_query::catalog::ex11_032 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_032::GALEMON_PICK;
use crate::decision::prompt::catalog::ex11_032::HAND_MAIN_GATE;
use crate::decision::prompt::catalog::ex11_032::PLAY_PICK;
use crate::decision::prompt::catalog::ex11_032::PTEROMON_PICK;
use crate::decision::prompt::catalog::ex11_032::SUSPEND_PICK;

/// 「特徴に「鳥」を含む緑のデジモンカード」 (the [When Digivolving] play candidate; DP cap applied
/// by caller).
fn green_avian_bird_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&Color::Green)
        && crate::card_query::catalog::ex11_032::TRAIT_CONTAINS_1.matches(&d)
}

/// The number of suspended Digimon on the field (both sides — "each suspended Digimon" is unqualified).
fn suspended_digimon_count(ctx: &Ctx) -> usize {
    (0..2usize)
        .flat_map(|__seat| ctx.game.battle(__seat))
        .filter(|i| {
            i.suspended()
                && top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_digimon())
        })
        .count()
}

/// Whether the controller currently controls a battle-area Digimon named [Shoto Kazama] — a Tamer.
fn controls_shoto_kazama(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        top_card_def(ctx.game, ctx.registry, i.iid())
            .is_some_and(|d| d.is_tamer() && d.matches_name(&query::NAME_EXACT_1))
    })
}

/// The controller's battle-area [Pteromon] iids (the digivolve target for the {Hand}[Main]).
fn own_pteromon(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.matches_name(&query::NAME_EXACT_2))
        })
        .map(|i| i.iid())
        .collect()
}

/// The controller's trash [Galemon] indices (the placement cost material).
fn galemon_trash_indices(ctx: &Ctx) -> Vec<usize> {
    ctx.game
        .trash(ctx.controller)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| query::NAME_EXACT_3.matches(&d))
        })
        .map(|(i, _)| i)
        .collect()
}

/// `{Hand}[Main]` legality gate (Q3762 single activation condition): control [Shoto Kazama] AND a
/// [Pteromon] AND ≥1 [Galemon] in trash.
fn can_hand_main(ctx: &Ctx) -> bool {
    controls_shoto_kazama(ctx)
        && !own_pteromon(ctx).is_empty()
        && !galemon_trash_indices(ctx).is_empty()
}

/// `{Hand}[Main]`: place 1 [Galemon] from trash under your [Pteromon], then it digivolves into THIS
/// hand card for a fixed cost of 3, ignoring requirements.
static HAND_MAIN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.activating_hand_idx().is_some() && controls_shoto_kazama(ctx),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&HAND_MAIN_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnTrashUnder {
            host: CostPlacementHost::Field {
                candidates: own_pteromon,
                prompt: &PTEROMON_PICK,
                auto_single: false,
            },
            accept: |d| query::NAME_EXACT_3.matches(&d),
            count: CostCardCount::Exact(1),
            auto_all: false,
            prompt: &GALEMON_PICK,
            below_top: false,
        }),
        benefit: &EffectStage::Process(|ctx, input| {
            let Some(pteromon) = input.paid().and_then(|paid| paid.placement_host(0)) else {
                return Ok(Outcome::Nothing);
            };
            let Some(hand_index) = ctx.activating_hand_idx() else {
                return Ok(Outcome::Nothing);
            };
            {
                Ok(Outcome::Sequence(vec![
                    // The [Pteromon] digivolves INTO this hand card for a fixed cost of 3, ignoring requirements.
                    Op::EffectDigivolveFromHand {
                        controller: ctx.controller,
                        target: pteromon,
                        hand_index,
                        payment: Payment::Specified(3),
                        requirements: crate::effect_evolution::catalog::ex11_032::IGNORE_ALL.mode(),
                        lines: LineScope::PrintedRequirements,
                        line_cost_cap: None,
                    },
                ]))
            }
        }),
    }),
};

/// `[When Digivolving]`: you may suspend 1 Digimon (Q5840 — either player's), then you may play 1
/// green [Avian]/[Bird] Digimon from hand with DP ≤ (3000 + 1000 × suspended count) free.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let play = |ctx: &Ctx| -> RunResult {
        let cap = 3000 + 1000 * suspended_digimon_count(ctx) as i32;
        let p = ctx.controller;
        let cands: Vec<(usize, CardId)> = ctx
            .game
            .own_hand()
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                ctx.registry
                    .get(c)
                    .is_some_and(|d| green_avian_bird_digimon(d) && d.is_dp_at_most(cap))
            })
            .map(|(i, c)| (i, c.clone()))
            .collect();
        if cands.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let opts = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&pos) = ctx
            .for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&(index, _)) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            player: p,
            zone: Zone::Hand,
            index,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    };
    let susp_pool = ctx.all_digimons(Filter::any_digimon());
    let suspend = if !susp_pool.is_empty() {
        ctx.pick_from_iids_prompt(susp_pool, 0, 1, &SUSPEND_PICK)?
            .first()
            .cloned()
            .map(|iid| Op::Suspend { iid })
    } else {
        None
    };
    match suspend {
        Some(op) => Ok(Outcome::then_sequence(vec![op], move |ctx, _| play(ctx))),
        None => play(ctx),
    }
}

/// Inherited `[Your Turn][Once Per Turn]` `When::WhenBattleWinDetermined` (self): after THIS Digimon wins a
/// battle it MAY unsuspend.
fn when_winning_unsuspend(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    match ctx.self_iid.clone() {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Unsuspend { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "EX11-032",
    name: "グランゲイルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::BIRD_DRAGON,
        crate::TypeTrait::VORTEX_WARRIORS,
        crate::TypeTrait::LIBERATOR,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Main]",
                "{手札}【メイン】",
                "｛手牌｝【主要】",
                "{手牌}【主要】",
            )),
            text: PromptText::new(
                "{Hand} [Main] If you have [Shoto Kazama], by placing 1 [Galemon] from your trash as your [Pteromon]'s bottom digivolution card, it digivolves into this card for a digivolution cost of 3, ignoring digivolution requirements.",
                "{手札}【メイン】自分の「風真照人」がいるなら、自分のトラッシュから、「ゲイルモン」1枚を自分の「プテロモン」の進化元の下に置くことで、そのデジモンをこのカードに進化条件を無視して進化コスト3で進化させる。",
                "｛手牌｝【主要】若場上存在我方的「風真照人」，從我方廢卡區中，將1張「暴風獸」放置在我方「翼角獸」的進化元下面，該數碼寶貝可無視進化條件耗費進化消耗值3進化成這張卡片。",
                "{手牌}【主要】若我方的场上存在“风真照人”，则可从我方的废弃区中，将1张“强风兽”置于我方“飞翼兽”的进化源最下方，并将该数码宝贝无视进化条件支付3费用进化成此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] You may suspend 1 Digimon. Then, you may play 1 3000 DP or lower green Digimon card with [Avian] or [Bird] in any of its traits from your hand without paying the cost. For each suspended Digimon, add 1000 to this effect's DP maximum.",
                "【進化時】デジモン1体をレストできる。その後、自分の手札から、特徴に「鳥」を含む緑のDP3000以下のデジモンカード1枚をコストを支払わずに登場できる。レスト状態のデジモン1体ごとに、この効果のDP上限+1000。",
                "【進化時】可使1隻數碼寶貝休息。之後，從我方手牌中，1張含有「鳥」特徵綠色DP值3000以下的數碼寶貝卡不需耗費消耗值即可登場。每有1隻休息狀態的數碼寶貝，此效果的DP上限+1000。",
                "【进化时】可以将1只数码宝贝转换为休息状态。此后，可以从我方的手牌中，不支付费用登场1张特征中包含“鸟”且DP不高于3000的绿色数码宝贝卡牌。场上每存在1只休息状态的数码宝贝，此效果的DP上限+1000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When this Digimon wins a battle, this [Vortex Warriors] trait Digimon may unsuspend.",
                "【自分のターン】[ターンに1回]このデジモンがバトルに勝ったとき、特徴に「ヴォルテクスウォリアー」を持つこのデジモンをアクティブにできる。",
                "【我方回合】［每回合1次］此數碼寶貝在對戰中獲勝時，擁有「渦旋戰士」特徵的此數碼寶貝可置為活動狀態。",
                "【我方的回合】[每回合1次]当此数码宝贝在战斗中胜利时，可以将拥有“旋风战士”特征的此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(can_hand_main)),
            stages: &HAND_MAIN_STAGES,
        }),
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
            When::WhenBattleWinDetermined,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_winning_unsuspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // [Shoto Kazama] Tamer (the {Hand}[Main] presence gate).
    static SHOTO: CardDef = CardDef {
        number: "T-SHOTO",
        name: "風真照人",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // [Pteromon] — the digivolve target (its printed line is irrelevant: reqs are ignored).
    static PTERO: CardDef = CardDef {
        number: "T-PTERO",
        name: "プテロモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::BIRD_DRAGON],
        ..CardDef::EMPTY
    };
    // [Galemon] — the trash placement material.
    static GALE: CardDef = CardDef {
        number: "T-GALE",
        name: "ゲイルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::BIRD_DRAGON],
        ..CardDef::EMPTY
    };
    // A green [Avian] Lv.3 (the [When Digivolving] free-play candidate).
    static AVI: CardDef = CardDef {
        number: "T-AVI",
        name: "Avimon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::AVIAN],
        ..CardDef::EMPTY
    };
    // A green Lv.4 base for Galemon's printed digivolve line (unused here) — used to make Pteromon a
    // valid stack (Pteromon's own top over an egg not needed).
    static G4: CardDef = CardDef {
        number: "T-G4",
        name: "Green4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 40;
        g
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.dp, 8000);
        assert!(test_base_traits(&CARD).any(|t| t == "ヴォルテクスウォリアー"));
        assert_eq!(CARD.digivolve[0].cost, 3);
    }

    // {Hand}[Main]: with [Shoto Kazama] + a [Pteromon] + [Galemon] in trash, place the Galemon under
    // Pteromon and digivolve Pteromon into GrandGalemon for a fixed cost of 3.
    #[test]
    fn hand_main_places_galemon_and_digivolves() {
        let reg = Registry::new(vec![&CARD, &SHOTO, &PTERO, &GALE, &G4]);
        let mut g = base();
        g.memory = 3; // pay the fixed cost 3
        g.players[0].battle.push(inst(1, &["T-SHOTO"], false)); // [Shoto Kazama]
        g.players[0].battle.push(inst(2, &["T-PTERO"], false)); // [Pteromon]
        g.players[0].hand = vec!["EX11-032".into()];
        g.players[0].trash = vec!["T-GALE".into()];
        g.players[0].deck = vec!["T-G4".into(); 2]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        // {Hand}[Main] on the GrandGalemon hand card (index 0).
        let mut r = e.act(Action::ActivateHandMain {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        let mut gate_answered = false;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseGrouped { .. } => {
                    gate_answered = true;
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // yes to the {Hand}[Main] activation gate, no to the later optional steps
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    let accept = !gate_answered;
                    gate_answered = true;
                    e.answer_choice(Answer::Bool(accept))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        let ptero = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("Pteromon instance");
        assert_eq!(
            ptero.stack_top().map(String::as_str),
            Some("EX11-032"),
            "Pteromon digivolved into GrandGalemon"
        );
        assert!(
            ptero.stack().iter().any(|s| s == "T-GALE"),
            "the [Galemon] was placed as a digivolution card (the cost)"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "EX11-032"),
            "the hand card was consumed"
        );
    }

    // Without [Shoto Kazama] the {Hand}[Main] is not activatable (no legal action offered).
    #[test]
    fn hand_main_needs_shoto_kazama() {
        let reg = Registry::new(vec![&CARD, &PTERO, &GALE]);
        let mut g = base();
        g.players[0].battle.push(inst(2, &["T-PTERO"], false));
        g.players[0].hand = vec!["EX11-032".into()];
        g.players[0].trash = vec!["T-GALE".into()];
        let e = Engine::new(g, &reg);
        let acts = crate::legal_actions(e.committed(), &reg).expect("board query settles");
        assert!(
            !acts
                .iter()
                .any(|a| matches!(a, Action::ActivateHandMain { .. })),
            "no [Shoto Kazama] → the {{Hand}}[Main] is not offered"
        );
    }

    // Inherited [Your Turn][OPT] (effect index 2): the carrier wins its battle and unsuspends —
    // the attack declaration suspended it, so ending unsuspended is the whole observation.
    #[test]
    fn inherited_win_unsuspends_the_carrier() {
        let reg = Registry::new(vec![&CARD, &AVI, &G4]);
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["EX11-032", "T-G4"], false)); // 4000, wears the box
        g.players[1].battle.push(inst(10, &["T-AVI"], true)); // 2000, suspended → attackable
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the weaker Digimon lost the battle"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "the winner unsuspended (it was suspended by its own attack declaration)"
        );
    }

    // [When Digivolving]: suspend 1 Digimon (raising the DP cap), then play a green [Avian] from hand.
    #[test]
    fn when_digivolving_suspend_then_play_avian() {
        let reg = Registry::new(vec![&CARD, &AVI, &G4]);
        let mut g = base();
        // Digivolve GrandGalemon over a Green Lv.4; another own Digimon to suspend; an [Avian] in hand.
        g.players[0].battle.push(inst(1, &["T-G4"], false));
        g.players[0].battle.push(inst(2, &["T-G4"], false));
        g.players[0].hand = vec!["EX11-032".into(), "T-AVI".into()];
        g.players[0].deck = vec!["T-G4".into(); 2]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    if let Some(&i) = options
                        .iter()
                        .find(|&&x| x == 2)
                        .or_else(|| options.first())
                    {
                        e.answer_choice(Answer::Iids(vec![i]))
                    } else {
                        e.answer_choice(Answer::Iids(vec![]))
                    }
                }
                DecisionKind::ChooseCards { .. } => {
                    assert!(
                        e.game().players[0]
                            .battle
                            .iter()
                            .find(|i| i.iid == 2)
                            .is_some_and(|i| i.suspended),
                        "the free-play candidates are read after the suspend commits"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-AVI")),
            "the green [Avian] Digimon entered play for free"
        );
    }

    // Regression (Q5842): the inherited "wins a battle" fires at the WIN DETERMINATION —
    // a win over a SECURITY Digimon also triggers, unsuspending the winner. Revert the box to
    // `When::WhenWinningBattle` (Digimon-vs-Digimon, actual-deletion gated) → the attacker stays
    // suspended after the security battle → this fails.
    #[test]
    fn inherited_win_fires_on_security_digimon_battle() {
        static TOP6: CardDef = CardDef {
            number: "T-TOP6",
            name: "Topmon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TOP6, &GALE]);
        let mut g = base();
        // GrandGalemon buried under an 11000 top (its inherited box live); attacks the player.
        let mut atk = inst(1, &["EX11-032", "T-TOP6"], false);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        // The opponent's security: a 3000-DP Digimon → a Security-Digimon battle the attacker wins.
        g.players[1].security = vec!["T-GALE".into(), "T-GALE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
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
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "the winner unsuspended on the Security-Digimon battle win (Q5842)"
        );
    }

    // §15-7-4: declining the gate places nothing and leaves this card in hand.
    #[test]
    fn declining_the_hand_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &SHOTO, &PTERO, &GALE, &G4]);
        let mut g = base();
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["T-SHOTO"], false));
        g.players[0].battle.push(inst(2, &["T-PTERO"], false));
        g.players[0].hand = vec!["EX11-032".into()];
        g.players[0].trash = vec!["T-GALE".into()];
        g.players[0].deck = vec!["T-G4".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateHandMain {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle); // decline the gate
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "EX11-032"),
            "the hand card stayed in hand"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-GALE"),
            "the [Galemon] stayed in the trash"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack().len()),
            Some(1),
            "the [Pteromon] did not digivolve"
        );
        assert_eq!(c.memory, 3, "nothing was paid");
    }

    use crate::state_selection_test_support::{input, instance as selection_b_instance};

    fn selection_b_game() -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 5;
        game.memory = 10;
        game.next_iid = 100;
        game
    }

    fn selection_b_default(decision: &Decision) -> Answer {
        match decision.kind.selection_kind() {
            DecisionKind::ChoosePendingEffect { options } => Answer::Number(options.len() as i32),
            _ if matches!(decision.kind, DecisionKind::Optional { .. }) => Answer::Optional(None),
            _ => crate::card_test_choices::first_complete_selection(&decision.kind),
        }
    }

    fn selection_b_drive<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        requested: Action,
        mut choose: impl FnMut(&Decision, &Game) -> Answer,
    ) -> Vec<crate::CompletedAction> {
        let action = crate::legal_actions(engine.game(), registry)
            .expect("legal board query")
            .into_iter()
            .find(|action| *action == requested)
            .expect("scenario action is currently legal");
        let mut result = input(engine, registry, Ok(action));
        let mut completed = Vec::new();
        for _ in 0..64 {
            completed.extend_from_slice(engine.completed_steps());
            if result != StepResult::AwaitDecision {
                assert_eq!(result, StepResult::Idle);
                return completed;
            }
            let decision = engine.decision().expect("paused decision").clone();
            let requested = choose(&decision, engine.game());
            let answer = match (&decision.kind, requested) {
                (DecisionKind::Optional { .. }, Answer::Bool(false)) => Answer::Optional(None),
                (DecisionKind::Optional { .. }, Answer::Iids(iids)) if iids.is_empty() => {
                    Answer::Optional(None)
                }
                (_, answer @ Answer::Optional(_)) => answer,
                (_, answer) => decision.kind.selected_answer(answer),
            };
            result = input(engine, registry, Err(answer));
        }
        panic!(
            "scenario exceeded the decision bound: {:?}",
            engine.decision()
        );
    }

    fn selection_b_options(decision: &Decision, expected: &[crate::Iid]) {
        let DecisionKind::ChooseDigimon { options, .. } = decision.kind.selection_kind() else {
            panic!("expected target selection")
        };
        assert_eq!(
            options, expected,
            "printed target conditions permit both orientations"
        );
    }

    fn selection_b_pick(chosen: Option<crate::Iid>) -> Answer {
        Answer::Iids(chosen.into_iter().collect())
    }

    #[test]
    fn selection_b_rested_suspend_target_uses_actual_rest_count_for_play_cap() {
        static FIVE_BIRD: CardDef = CardDef {
            number: "T-SELECTION-BIRD5",
            name: "Five Bird",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            traits: &[crate::TypeTrait::AVIAN],
            ..CardDef::EMPTY
        };
        static SIX_BIRD: CardDef = CardDef {
            number: "T-SELECTION-BIRD6",
            name: "Six Bird",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(6),
            traits: &[crate::TypeTrait::AVIAN],
            ..CardDef::EMPTY
        };
        let plain = &crate::cards::card_st1_03::CARD;
        // G4 and the two boundary-DP birds are explicit fixtures.
        let registry = Registry::new(vec![&CARD, &G4, plain, &FIVE_BIRD, &SIX_BIRD]);
        for chosen in [Some(10), Some(11), None] {
            let mut game = selection_b_game();
            game.players[0].battle = vec![
                selection_b_instance(1, &[G4.number], false),
                selection_b_instance(3, &[plain.number], true),
            ];
            game.players[0].hand = vec![
                CARD.number.into(),
                FIVE_BIRD.number.into(),
                SIX_BIRD.number.into(),
            ];
            game.players[0].deck = vec![plain.number.into(); 3];
            game.players[1].battle = vec![
                selection_b_instance(10, &[plain.number], true),
                selection_b_instance(11, &[plain.number], false),
            ];
            let mut engine = Engine::new(game, &registry);
            let (mut suspend, mut play) = (false, false);
            selection_b_drive(
                &mut engine,
                &registry,
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                },
                |d, _| {
                    if d.prompt.label.as_ref() == Some(SUSPEND_PICK.text()) {
                        suspend = true;
                        selection_b_options(d, &[1, 3, 10, 11]);
                        selection_b_pick(chosen)
                    } else if d.prompt.label.as_ref() == Some(PLAY_PICK.text()) {
                        play = true;
                        let DecisionKind::ChooseCards { options, .. } = d.kind.selection_kind()
                        else {
                            panic!("play choice")
                        };
                        let expected = if chosen == Some(11) {
                            vec![FIVE_BIRD.number.to_string(), SIX_BIRD.number.to_string()]
                        } else {
                            vec![FIVE_BIRD.number.to_string()]
                        };
                        assert_eq!(
                            *options, expected,
                            "same-state selection adds no rested Digimon to the printed count"
                        );
                        Answer::Indices(vec![0])
                    } else {
                        selection_b_default(d)
                    }
                },
            );
            assert!(
                suspend && play,
                "independent play still resolves after declining suspend"
            );
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().is_some_and(|c| c == FIVE_BIRD.number))
            );
            assert!(
                engine.game().players[0]
                    .hand
                    .iter()
                    .any(|c| c == SIX_BIRD.number)
            );
            assert!(
                engine.game().players[1]
                    .battle
                    .iter()
                    .any(|i| i.iid == 11 && i.suspended == (chosen == Some(11)))
            );
        }
    }
}
