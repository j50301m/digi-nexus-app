//! BT24-016 Lamiamon（ラミアモン） — Digimon / Red / Lv.5 / DP 7000 / play 7 / Ultimate / Virus /
//!   [Dragonkin]/[LIBERATOR].
//! Digivolve: Red Lv.4: Cost 3.
//! [Effect]
//!   {Hand} [Main] If you have [Owen Dreadnought], by placing 1 [Dimetromon] from your trash as any
//!     of your [Elizamon]'s bottom digivolution card, it digivolves into this card for a
//!     digivolution cost of 3, ignoring digivolution requirements.
//!   [When Digivolving] [When Attacking] [Once Per Turn] Your opponent places 1 card from their hand
//!     as the bottom security card. Then, trash their top security card.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When your opponent's security stack is removed from, you may play 1
//!     5000 DP or lower [Reptile] or [Dragonkin] trait Digimon card from your hand without paying
//!     the cost.
//! [Security] (none)
//!
//! References: Q5586, Q5587, Q5588, §15-14, §15-16, §15-8-5.

use crate::card_query::catalog::bt24_016 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_016::HAND_MAIN_GATE;
use crate::decision::prompt::catalog::bt24_016::HOST_PICK;
use crate::decision::prompt::catalog::bt24_016::OPP_PLACE_PROMPT;
use crate::decision::prompt::catalog::bt24_016::PLACE_TRASH_PICK;
use crate::decision::prompt::catalog::bt24_016::PLAY_FROM_HAND_GATE;

/// "If you have [Owen Dreadnought]" — a field Digimon/Tamer named exactly that (alias-aware).
fn has_owen_dreadnought(ctx: &Ctx) -> bool {
    common::controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| {
        d.matches_name(&query::NAME_EXACT_1)
    })
}

/// The field [Elizamon] hosts controlled by `ctx.controller` (top card named [Elizamon]).
fn elizamon_hosts(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| ctx.matches_name(iid, &query::NAME_EXACT_2))
        .collect()
}

/// The trash indices of `ctx.controller`'s [Dimetromon] cards.
fn dimetromon_trash_indices(ctx: &Ctx) -> Vec<usize> {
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

/// The `{Hand}[Main]` legality condition (Q5587 — its own activation): you have [Owen Dreadnought],
/// a field [Elizamon] host, and a [Dimetromon] in the trash.
fn hand_main_condition(ctx: &Ctx) -> bool {
    has_owen_dreadnought(ctx)
        && !elizamon_hosts(ctx).is_empty()
        && !dimetromon_trash_indices(ctx).is_empty()
}

/// `{Hand}[Main]` (M6): place 1 trash [Dimetromon] as an [Elizamon]'s bottom digivolution card,
/// then that Elizamon digivolves into Lamiamon for a fixed cost of 3 (ignoring requirements; the
/// WouldDigivolve discount window opens automatically, Q5586).
static HAND_MAIN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.activating_hand_idx().is_some() && hand_main_condition(ctx),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&HAND_MAIN_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnTrashUnder {
            host: CostPlacementHost::Field {
                candidates: elizamon_hosts,
                prompt: &HOST_PICK,
                auto_single: false,
            },
            accept: |d| query::NAME_EXACT_3.matches(&d),
            count: CostCardCount::Exact(1),
            auto_all: false,
            prompt: &PLACE_TRASH_PICK,
            below_top: false,
        }),
        benefit: &EffectStage::Process(|ctx, input| {
            let Some(host) = input.paid().and_then(|paid| paid.placement_host(0)) else {
                return Ok(Outcome::Nothing);
            };
            let Some(hand_index) = ctx.activating_hand_idx() else {
                return Ok(Outcome::Nothing);
            };
            {
                Ok(Outcome::Sequence(vec![
                    // "it digivolves into this card for a digivolution cost of 3, ignoring digivolution
                    // requirements" — M6 fixed-cost DigivolveFromHand (opens the discount window, Q5586).
                    Op::EffectDigivolveFromHand {
                        controller: ctx.controller,
                        target: host,
                        hand_index,
                        payment: Payment::Specified(3),
                        requirements: crate::effect_evolution::catalog::bt24_016::IGNORE_ALL.mode(),
                        lines: LineScope::PrintedRequirements,
                        line_cost_cap: None,
                    },
                ]))
            }
        }),
    }),
};

/// `[When Digivolving]`/`[When Attacking][OPT]`: the OPPONENT places 1 hand card as the bottom
/// security card (their choice), then their top security card is trashed.
fn opp_security_shuffle(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    // "Your opponent places 1 card from their hand as the bottom security card." — the OPPONENT
    // chooses (mandatory; do-what-you-can with an empty hand).
    let opp_hand = ctx.game.hand_len(opp);
    if opp_hand > 0 {
        let picked =
            ctx.pick_cards_for_prompt(opp, opp, CardZone::Hand, 1, 1, &OPP_PLACE_PROMPT)?;
        if let Some(&index) = picked.first() {
            ops.push(Op::PlaceHandCardOnSecurityTopFacedown {
                player: opp,
                index,
                bottom: true, // "as the BOTTOM security card"
                face_up: false,
            });
        }
    }
    // "Then, trash their top security card." — the top after the placement (their original top; a
    // bottom placement never shadows the top).
    ops.push(Op::TrashSecurityTop { player: opp, n: 1 });
    Ok(Outcome::Sequence(ops))
}

/// Inherited `[All Turns][OPT]`: when your OPPONENT's security stack is removed from, you MAY play
/// 1 ≤5000 DP [Reptile]/[Dragonkin] Digimon card from your hand without paying the cost.
fn inherited_security_removed(ctx: &ActivationCtx) -> RunResult {
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "your opponent's security stack" — the removed stack must be the opponent's.
    if !players.contains(&(1 - ctx.controller)) {
        return Ok(Outcome::Nothing);
    }
    common::play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand],
        reptile_dragonkin_le5000_digimon,
        &PLAY_FROM_HAND_GATE,
    )
}

/// "1 5000 DP or lower [Reptile] or [Dragonkin] trait Digimon card".
fn reptile_dragonkin_le5000_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.dp().matches(|dp| dp <= 5000)
        && (crate::card_query::catalog::bt24_016::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt24_016::TRAIT_EXACT_2.matches(&d))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-016",
    name: "ラミアモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DRAGONKIN, crate::TypeTrait::LIBERATOR],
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
                "{Hand} [Main] If you have [Owen Dreadnought], by placing 1 [Dimetromon] from your trash as any of your [Elizamon]'s bottom digivolution card, it digivolves into this card for a digivolution cost of 3, ignoring digivolution requirements.",
                "{手札}【メイン】自分の「オーウェン・ドレッドノート」がいるなら、自分のトラッシュから、「ディメトロモン」1枚を自分の「エリザモン」の進化元の下に置くことで、そのデジモンをこのカードに進化条件を無視して進化コスト3で進化させる。",
                "｛手牌｝【主要】若場上存在我方的「歐文・德雷德諾特」，從我方廢卡區中，將1張「異齒龍獸」放置在我方「褶襟蜥蜴獸」的進化元下面，該數碼寶貝可無視進化條件耗費進化消耗值3進化成這張卡片。",
                "{手牌}【主要】若我方的场上存在“欧文·德雷德诺特”，则可从我方的废弃区中，将1张“异齿长棘兽”置于我方“皇后襟蜥兽”的进化源最下方，并将该数码宝贝无视进化条件支付3费用进化成此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターンに1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] Your opponent places 1 card from their hand as the bottom security card. Then, trash their top security card.",
                "【進化時】【アタック時】[ターンに1回]相手は自身の手札1枚をセキュリティの下に置く。その後、相手のセキュリティを上から1枚破棄する。",
                "【進化時】【攻擊時】［每回合1次］對方將1張自身的手牌放置在安全區下面。之後，從對方安全區最上面廢除1張卡片。",
                "【进化时】【攻击时】[每回合1次]对方将其1张手牌置于其安防区的最下方。此后，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When your opponent's security stack is removed from, you may play 1 5000 DP or lower [Reptile] or [Dragonkin] trait Digimon card from your hand without paying the cost.",
                "【お互いのターン】[ターンに1回]相手のセキュリティが減ったとき、自分の手札から、特徴に「爬虫類型」/「竜人型」を持つDP5000以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】［每回合1次］對方安全區卡片減少時，從我方手牌中，1張擁有「爬蟲類型」/「龍人型」特徵DP值5000以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合】[每回合1次]当对方的安防卡牌减少时，可以从我方的手牌中，不支付费用登场1张拥有“爬虫类型”/“龙人型”特征且DP不高于5000的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(hand_main_condition)),
            stages: &HAND_MAIN_STAGES,
        }),
        // [When Digivolving][When Attacking][Once Per Turn] — the combined box (single OPT key).
        Effect::new(
            When::WhenDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| opp_security_shuffle(ctx),
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_security_removed(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // BT23-005-Elizamon-shaped host: Red Lv.3, with the "-1 when this would digivolve into a
    // [Reptile]/[Dragonkin] Digimon" reducer + named [Elizamon]. (Lamiamon is [Dragonkin].)
    fn eliza_reduce(ctx: &Ctx) -> RunResult {
        if ctx.game.turn() != ctx.controller {
            return Ok(crate::OutcomeData::Nothing);
        }
        let crate::LiveEvent::WouldDigivolve { iid, into, .. } = &ctx.event else {
            return Ok(crate::OutcomeData::Nothing);
        };
        if ctx.self_iid.clone() != Some(iid.clone()) {
            return Ok(crate::OutcomeData::Nothing);
        }
        let into_ok = ctx.registry.get(into).is_some_and(|d| {
            d.printed_card_type() == CardType::Digimon
                && (TraitRef::test_exact("爬虫類型").matches(&d)
                    || TraitRef::test_exact("竜人型").matches(&d))
        });
        if !into_ok {
            return Ok(crate::OutcomeData::Nothing);
        }
        Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
            cost_sequence: Vec::new(),
            replace: crate::ReplaceData::ReduceDigivolveCost(1),
        }))
    }
    static ELIZAMON: CardDef = CardDef {
        number: "T-ELIZA",
        name: "エリザモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::REPTILE],
        effects: &[Effect::new(
            When::WouldDigivolve,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| eliza_reduce(ctx),
            },
        )],
        ..CardDef::EMPTY
    };
    static DIMETROMON: CardDef = CardDef {
        number: "T-DIME",
        name: "ディメトロモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::DRAGONKIN],
        ..CardDef::EMPTY
    };
    static OWEN: CardDef = CardDef {
        number: "T-OWEN",
        name: "オーウェン・ドレッドノート",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A ≤5000 DP [Reptile] Digimon for the inherited free-play.
    static REPTILE5K: CardDef = CardDef {
        number: "T-REP5",
        name: "Reptile5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::REPTILE],
        ..CardDef::EMPTY
    };
    static OPPCARD: CardDef = CardDef {
        number: "T-OPPC",
        name: "Oppcardmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.digivolve.len(), 1);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.level == Some(4) && r.cost == 3)
        );
        assert!(reptile_dragonkin_le5000_digimon(LiveCard::loose(
            &REPTILE5K
        )));
        assert!(
            !reptile_dragonkin_le5000_digimon(LiveCard::loose(&DIMETROMON)),
            "6000 DP is over the cap"
        );
    }

    // Q5587: without [Owen Dreadnought] the {Hand}[Main] can't even be declared.
    #[test]
    fn hand_main_not_offered_without_owen() {
        let reg = Registry::new(vec![&CARD, &ELIZAMON, &DIMETROMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT24-016".into()];
        g.players[0].battle.push(inst(1, &["T-ELIZA"], false));
        g.players[0].trash = vec!["T-DIME".into()];
        assert!(
            !crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateHandMain {
                    player: 0,
                    hand_idx: 0
                }),
            "no [Owen Dreadnought] → the {{Hand}}[Main] can't be declared"
        );
    }

    // Q5586: with Owen + an Elizamon host + a trash Dimetromon, the {Hand}[Main] digivolves
    // Elizamon into Lamiamon for 3, and Elizamon's own -1 reducer stacks → 2 paid.
    #[test]
    fn hand_main_digivolves_for_three_minus_one_reducer() {
        let reg = Registry::new(vec![&CARD, &ELIZAMON, &DIMETROMON, &OWEN, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT24-016".into()];
        g.players[0].battle.push(inst(1, &["T-ELIZA"], false)); // the [Elizamon] host
        g.players[0].battle.push(inst(2, &["T-OWEN"], false)); // [Owen Dreadnought] (a Tamer)
        g.players[0].trash = vec!["T-DIME".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // the §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateHandMain {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT24-016"),
            "Elizamon digivolved into Lamiamon"
        );
        assert!(
            host.stack().iter().any(|c| c == "T-DIME"),
            "Dimetromon was placed under as a digivolution card"
        );
        assert_eq!(
            c.memory,
            8 - 2,
            "Q5586: cost 3 − 1 (Elizamon reducer) = 2 paid"
        );
        // Lamiamon left the hand (it is now the host's top). The §8-1-3 digivolve draw refills the
        // hand with 1 deck card (T-FILL), so the hand is not empty — it just no longer holds Lamiamon.
        assert!(
            !c.players[0].hand.iter().any(|h| h == "BT24-016"),
            "Lamiamon left the hand (it is now the top)"
        );
    }

    // §15-7-4: declining the gate places nothing and leaves Lamiamon in hand.
    #[test]
    fn declining_the_hand_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &ELIZAMON, &DIMETROMON, &OWEN, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT24-016".into()];
        g.players[0].battle.push(inst(1, &["T-ELIZA"], false));
        g.players[0].battle.push(inst(2, &["T-OWEN"], false));
        g.players[0].trash = vec!["T-DIME".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateHandMain {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)), // decline the gate
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 8, "no digivolve cost was paid");
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-DIME"),
            "the [Dimetromon] stayed in the trash"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT24-016"),
            "Lamiamon stayed in hand"
        );
    }

    // [When Digivolving]/[When Attacking]: the opponent places a hand card at the bottom of their
    // security, then their top security card is trashed.
    #[test]
    fn when_attacking_opp_places_bottom_then_trashes_top() {
        let reg = Registry::new(vec![&CARD, &FILLER, &OPPCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        // Lamiamon on the field, ready to attack (summoning sickness cleared).
        g.players[0].battle.push(inst(1, &["BT24-016"], false));
        g.players[1].hand = vec!["T-OPPC".into()];
        // Opponent security: bottom = FILLER(index 0), top = OPPCARD(index 1, the trash victim).
        g.players[1].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-OPPC".into()),
        ];
        g.players[1].battle.push(inst(10, &["T-OPPC"], true)); // a SUSPENDED attack target (§11-2-7-1)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let sec = &c.players[1].security;
        // Bottom (index 0) is now the placed hand card; the original top (OPPCARD) was trashed.
        assert_eq!(
            sec.first().map(|s| s.card.number().clone()),
            Some("T-OPPC".to_string()),
            "the opponent's hand card landed at the bottom of security"
        );
        assert!(
            sec.last().map(|s| s.card.as_str()) == Some("T-FILL"),
            "the original top (OPPCARD) was trashed → FILLER is now the top"
        );
        assert!(
            c.players[1].trash.iter().any(|t| t == "T-OPPC"),
            "the top security card was trashed"
        );
    }

    // Inherited [All Turns][OPT]: when the OPPONENT's security is removed, you MAY play a ≤5000 DP
    // [Reptile] Digimon from your hand for free.
    #[test]
    fn inherited_plays_reptile_when_opp_security_removed() {
        let reg = Registry::new(vec![&CARD, &REPTILE5K, &FILLER, &OPPCARD]);
        let mut g = Game::new();
        g.turn = 0; // your turn — you attack into the opponent's security
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        // A host carrying Lamiamon buried (the inherited box carrier), able to attack.
        g.players[0]
            .battle
            .push(inst(1, &["BT24-016", "T-OPPC"], false));
        g.players[0].hand = vec!["T-REP5".into()];
        g.players[1].security = vec![SecCard::down("T-FILL".into())]; // removed by the attack
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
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
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-REP5")),
            "the ≤5000 [Reptile] Digimon was played from the hand for free"
        );
        assert!(
            !c.players[0].hand.iter().any(|h| h == "T-REP5"),
            "it left the hand"
        );
        assert_eq!(c.memory, 5, "played WITHOUT paying the cost");
    }
}
