//! An op that did nothing reports `Failed`, and says why.
//!
//! Every guarded op the census in `actual_operation_outcomes_tests.rs` used to list as "no case yet" gets two
//! boards here: one that blocks it (the report must be `Failed` and a [`Refusal`] must name
//! the reason the refusing line tested), and one on which it works (the report must be `Took`
//! — so the handler is not answering `Failed` to everything). The census reads
//! [`blocked_case_ops`] to keep its classification and this table paired.

use crate::sim::actual_operation_outcomes_tests::{Blocking, blocking};
use crate::sim::{BoxIdx, EffectSource, Sim};
use crate::*;

/// A stand-in for the card-authored label the two named-under-card ops carry. These cases drive
/// the ops directly, with no card behind them.
static NAMED_PICK: PromptRef = PromptRef::new(
    "Choose the specified digivolution card",
    "指定の進化元カードを選ぶ",
    "選擇指定的進化元卡片",
    "选择指定的进化源卡片",
);

fn inst(iid: Iid, stack: &[&str]) -> Instance {
    Instance::new(iid, stack.iter().map(|c| c.to_string()).collect())
}

/// p0's main phase, memory on p0's side: p0 has the effect source (iid 1) and a Lv.3 (iid 2),
/// p1 has a Lv.4 (iid 10).
fn board() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 5;
    g.next_iid = 50;
    g.players[0].deck = vec!["T-FILL".into(); 6];
    g.players[1].deck = vec!["T-FILL".into(); 6];
    g.players[0].battle.push(inst(1, &["T-SRC"]));
    g.players[0].battle.push(inst(2, &["T-FILL"]));
    g.players[1].battle.push(inst(10, &["T-PLAIN"]));
    g
}

// ───────────────────────────── fixtures ─────────────────────────────

/// The card whose effect issues every op.
static SRC: CardDef = CardDef {
    number: "T-SRC",
    name: "Sourcemon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    ..CardDef::EMPTY
};
static FILL: CardDef = CardDef {
    number: "T-FILL",
    name: "Fillmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};
/// A second printing of [Fillmon] with more DP, so a DP-threshold play lock can bar one copy of
/// the name and not the other.
static FILL_BIG: CardDef = CardDef {
    number: "T-FILLB",
    name: "Fillmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    ..CardDef::EMPTY
};
static PLAIN: CardDef = CardDef {
    number: "T-PLAIN",
    name: "Plainmon",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    ..CardDef::EMPTY
};
/// A Lv.4 whose printed line accepts a red Lv.3 for 2.
static LV4: CardDef = CardDef {
    number: "T-LV4",
    name: "Fourmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    ..CardDef::EMPTY
};
/// A Lv.4 whose only line wants a BLUE Lv.3 — no red source meets it.
static LV4_BLUE_LINE: CardDef = CardDef {
    number: "T-LV4B",
    name: "Bluelinemon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    ..CardDef::EMPTY
};
/// A DNA card: two red Lv.3 sources, cost 0.
static DNA: CardDef = CardDef {
    blast_dna: Some(["Fillmon", "Fillmon"]),
    number: "T-DNA",
    name: "Dnamon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Red),
            level: Some(3),
        },
        right: DnaSourceSpec {
            color: Some(Color::Red),
            level: Some(3),
        },
        cost: 0,
    }],
    ..CardDef::EMPTY
};
static TAMER: CardDef = CardDef {
    number: "T-TAMER",
    name: "Tamermon",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(2),
    ..CardDef::EMPTY
};
/// A spirit that digivolves onto a red Tamer.
static SPIRIT: CardDef = CardDef {
    number: "T-SPIRIT",
    name: "Spiritmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::Requirement {
            printed_cost_level: 3,
        },
        color: Some(Color::Red),
        cost: SpiritCost::Memory(2),
        ..SpiritEvolution::EMPTY
    }],
    ..CardDef::EMPTY
};
/// An app-fusion card: from a [Fillmon] carrying a [Linkmon] link card, cost 1.
static APP: CardDef = CardDef {
    number: "T-APP",
    name: "Appmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    app_fusion: &[AppFusionReq {
        link_card: "Linkmon",
        from_name: "Fillmon",
        cost: 1,
    }],
    ..CardDef::EMPTY
};
static LINK: CardDef = CardDef {
    number: "T-LINK",
    name: "Linkmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(2),
    ..CardDef::EMPTY
};
/// The BT13-007 shape: `[Breeding][Your Turn] All of your Digimon can't digivolve.`
static LOCK: CardDef = CardDef {
    number: "T-LOCK",
    name: "Lockmon",
    card_type: CardType::DigiEgg,
    colors: &[Color::White],
    level: CardNumber::new(2),
    rules: &[RuleEffect {
        active_at: ActiveAt::BreedingTop,
        turn: TurnScope::YourTurn,
        lock: RuleLock::OwnDigivolveWhileBreeding,
        condition: RuleEffect::UNCONDITIONAL,
    }],
    ..CardDef::EMPTY
};

/// An Option with an inert `[Main]`.
static OPTION: CardDef = CardDef {
    number: "T-OPT",
    name: "Optionmon",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(1),
    effects: &[Effect::option_use(EffectProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |_| Ok(crate::OutcomeData::Nothing),
    })],
    ..CardDef::EMPTY
};
/// A DUAL card whose Option side has an inert `[Main]`.
static DUAL: CardDef = CardDef {
    number: "T-DUAL",
    name: "Dualmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    dual: Some(DualSide {
        name: "Test Option",
        colors: &[Color::Red],
        use_cost: CardNumber::new(2),
        option_effect: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| Ok(crate::OutcomeData::Nothing),
        })],
    }),
    ..CardDef::EMPTY
};
static TOKEN: CardDef = CardDef {
    number: "T-TOKEN",
    name: "Tokenmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    token: true,
    ..CardDef::EMPTY
};
/// A card with a `[Link]` box (no condition, cost 0).
static LINKABLE: CardDef = CardDef {
    number: "T-LINKR",
    name: "Linkablemon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(2),
    link: Some(LinkReq {
        min_level: None,
        traits: &[],
        name: None,
        cost: 0,
        name_exact: None,
        in_text: None,
    }),
    ..CardDef::EMPTY
};
/// A DigiXros card: one [Fillmon] material, −1 per material.
static XROS: CardDef = CardDef {
    number: "T-XROS",
    name: "Xrosmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(5),
    digixros: &[XrosReq {
        materials: &[XrosMaterialSpec {
            name: crate::NameRequirement::Exact(&["Fillmon"]),
            ..XrosMaterialSpec::EMPTY
        }],
        cost_reduction: 1,
        distinct_numbers: false,
        distinct_names: false,
    }],
    ..CardDef::EMPTY
};
static EGG: CardDef = CardDef {
    number: "T-EGG",
    name: "Eggmon",
    card_type: CardType::DigiEgg,
    colors: &[Color::Red],
    level: CardNumber::new(2),
    ..CardDef::EMPTY
};
/// The ST21-02 shape: `[All Turns] Your opponent can't gain memory other than by Tamer effects.`
static MEMORY_LOCK: CardDef = CardDef {
    number: "T-MEMLOCK",
    name: "Memlockmon",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    rules: &[RuleEffect {
        active_at: ActiveAt::Top,
        turn: TurnScope::Always,
        lock: RuleLock::OpponentMemoryGain,
        condition: RuleEffect::UNCONDITIONAL,
    }],
    ..CardDef::EMPTY
};

/// A Digimon with one `[Main]` box (a grantable / activatable box).
static GRANTER: CardDef = CardDef {
    number: "T-GRANTER",
    name: "Grantermon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta: 1,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

/// BT9-109's shape, reduced to what a digivolution-card trash reads: while buried, it bars an
/// effect from trashing a card of its own name out of the stack it sits in.
static UNDER_GUARD: CardDef = CardDef {
    number: "T-UGUARD",
    name: "Uguardmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| {
            vec![Modifier::UnderCardTrashGuard(UnderCardGuard::NameIs(
                &const { crate::NameRef::test_exact("Uguardmon") },
            ))]
        }),
    }],
    ..CardDef::EMPTY
};

/// BT7-055's shape, reduced to what an unsuspend reads: while buried, its host owes a hand card
/// before it may unsuspend.
static UNSUSPEND_TAX: CardDef = CardDef {
    number: "T-UTAX",
    name: "Utaxmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::UnsuspendTax]),
    }],
    ..CardDef::EMPTY
};

static SEARCH: PromptRef = PromptRef::new(
    "Choose a security card to add to your hand",
    "手札に加えるセキュリティのカードを選ぶ",
    "選擇要加入手牌的安全區卡",
    "选择要加入手牌的安防区卡牌",
);

fn registry() -> Registry {
    Registry::new(vec![
        &SRC,
        &FILL,
        &FILL_BIG,
        &PLAIN,
        &LV4,
        &LV4_BLUE_LINE,
        &DNA,
        &TAMER,
        &SPIRIT,
        &APP,
        &LINK,
        &LOCK,
        &OPTION,
        &DUAL,
        &TOKEN,
        &LINKABLE,
        &XROS,
        &EGG,
        &MEMORY_LOCK,
        &GRANTER,
        &UNDER_GUARD,
        &UNSUSPEND_TAX,
    ])
}

/// An in-flight attack by p0's iid 2 on the player, so the attack-window ops have a context.
fn in_flight_attack(g: &mut Game) {
    g.current_attack = Some(crate::AttackStateData {
        attack_id: 1,
        attacker: 2,
        target: crate::AttackTargetData::Player,
        attacker_card: None,
        target_card: None,
        declared_target: Some(crate::AttackTargetData::Player),
        declared_target_card: None,
        ended: false,
        piercing_pending: false,
        by_execute: false,
    });
}

/// Suspend p0's iid 2.
fn suspended(g: &mut Game) {
    for i in g.players[0].battle.iter_mut() {
        if i.iid == 2 {
            i.suspended = true;
        }
    }
}

/// p1's iid 10 suspended — the §11-2-7-1 legal target an optional Digimon attack can be offered.
fn opponent_suspended(g: &mut Game) {
    for i in g.players[1].battle.iter_mut() {
        if i.iid == 10 {
            i.suspended = true;
        }
    }
}

/// p1's `T-MEMLOCK` as iid 11: p0's non-Tamer effects can't gain memory.
fn memory_lock(g: &mut Game) {
    g.players[1].battle.push(inst(11, &["T-MEMLOCK"]));
}

/// p0's Tamer as iid 3, with `under` stored face up beneath it (§4-4-2).
fn tamer_with(g: &mut Game, under: &[&str]) {
    let mut stack: Vec<&str> = under.to_vec();
    stack.push("T-TAMER");
    g.players[0].battle.push(inst(3, &stack));
}

/// Give p0's iid 2 the digivolution card `under` (the stack becomes `[under, T-FILL]`).
fn stacked(g: &mut Game, under: &str) {
    for i in g.players[0].battle.iter_mut() {
        if i.iid == 2 {
            i.stack_mut().insert(0, under.to_string().into());
        }
    }
}

/// Give p0's iid 2 the link cards `links`.
fn linked(g: &mut Game, links: &[&str]) {
    for i in g.players[0].battle.iter_mut() {
        if i.iid == 2 {
            i.links = links
                .iter()
                .map(|c| c.to_string())
                .map(Into::into)
                .collect();
        }
    }
}

/// The King Drasil lock, live: a `T-LOCK` egg in p0's breeding area on p0's turn.
fn breeding_lock(g: &mut Game) {
    g.players[0].breeding.push(inst(20, &["T-LOCK"]));
}

/// A `Restriction::Digivolve` on `iid`.
fn cant_digivolve(g: &mut Game, iid: Iid) {
    for i in g.players[0].battle.iter_mut() {
        if i.iid == iid {
            i.buffs.push(Buff::rule(
                BuffKind::Restrict(Restriction::Digivolve),
                crate::DurationData::ThisTurn,
            ));
        }
    }
}

// ───────────────────────────── the table ─────────────────────────────

type Setup = Box<dyn Fn(&mut Game)>;

fn revealed_setup(setup: impl Fn(&mut Game), player: Pid, n: u8) -> impl Fn(&mut Game) {
    move |game| {
        setup(game);
        let registry = registry();
        let mut sim = Sim::new(game, &registry, &[]);
        sim.begin_owned_deck_reveal(player, n)
            .expect("fixture reveal");
    }
}

/// One board on which an op does nothing, and the refusal it must record (`None` for a path the
/// player chose — a declined "may" — which refuses nothing).
pub(super) struct Blocked {
    pub name: &'static str,
    pub setup: Setup,
    pub op: Op,
    pub controller: Pid,
    pub answers: Vec<Answer>,
    pub refusal: Option<Refusal>,
}

/// One board on which the same op takes effect.
pub(super) struct Working {
    pub name: &'static str,
    pub setup: Setup,
    pub op: Op,
    pub controller: Pid,
    pub answers: Vec<Answer>,
}

fn blocked(
    name: &'static str,
    setup: impl Fn(&mut Game) + 'static,
    op: Op,
    refusal: Refusal,
) -> Blocked {
    Blocked {
        name,
        setup: Box::new(setup),
        op,
        controller: 0,
        answers: Vec::new(),
        refusal: Some(refusal),
    }
}

fn working(name: &'static str, setup: impl Fn(&mut Game) + 'static, op: Op) -> Working {
    Working {
        name,
        setup: Box::new(setup),
        controller: 0,
        answers: if matches!(
            &op,
            crate::OpData::DnaDigivolve { .. }
                | crate::OpData::DnaDigivolveFromTrash { .. }
                | crate::OpData::DnaDigivolveMixedZone { .. }
                | crate::OpData::BlastDnaDigivolve { .. }
        ) {
            vec![Answer::Indices(vec![0, 1])]
        } else {
            vec![]
        },
        op,
    }
}

fn refused(iid: Iid, reason: FailReason) -> Refusal {
    Refusal::new(Some(iid), reason)
}

fn refused_none(reason: FailReason) -> Refusal {
    Refusal::new(None, reason)
}

/// Every blocked case, grouped by the handler file that refuses.
pub(super) fn blocked_cases() -> Vec<Blocked> {
    let mut v = Vec::new();
    v.extend(digivolve_blocked());
    v.extend(pile_blocked());
    v.extend(zone_blocked());
    v.extend(buff_blocked());
    v.extend(another_players_card_blocked());
    v
}

/// Every working case (the controls for [`blocked_cases`]).
pub(super) fn working_cases() -> Vec<Working> {
    let mut v = Vec::new();
    v.extend(digivolve_working());
    v.extend(pile_working());
    v.extend(zone_working());
    v.extend(buff_working());
    v
}

/// One op per blocked case — what the census pairs its classification against.
pub(super) fn blocked_case_ops() -> Vec<Op> {
    blocked_cases()
        .into_iter()
        .map(|c| c.op)
        .filter(|op| {
            !matches!(
                op,
                crate::OpData::PlayRevealedCardWithPayment { .. }
                    | crate::OpData::DigivolveRevealed { .. }
            )
        })
        .collect()
}

// ── the handlers that compare the card's owner with the controller ──

/// p1's `T-FILL` at iid 12 — the same card as p0's iid 2, so only the owner differs.
fn opponent_fill(g: &mut Game) {
    g.players[1].battle.push(inst(12, &["T-FILL"]));
}

/// p1's Tamer, iid 11, with `under` stored beneath it.
fn opponent_tamer_with(g: &mut Game, under: &[&str]) {
    let mut stack: Vec<&str> = under.to_vec();
    stack.push("T-TAMER");
    g.players[1].battle.push(inst(11, &stack));
}

/// The ops whose handler refuses a card the controller does not own — the claim
/// `protection::Silence::RefusesAnotherPlayersCard` makes about them. p0 issues each op against
/// p1's copy of the very card the working case uses (iid 12, or the Tamer iid 11), so the owner
/// check is the only thing that can refuse — and it must, before anything moves.
fn another_players_card_blocked() -> Vec<Blocked> {
    vec![
        blocked(
            "EffectDigivolveFromTrash — another player's source",
            |g| {
                g.players[0].trash = vec!["T-LV4".into()];
                opponent_fill(g);
            },
            crate::OpData::EffectDigivolveFromTrash {
                controller: 0,
                target: 12,
                trash_index: 0,
                payment: Payment::WithoutPaying,
                requirements: RequirementMode::RESPECT,
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            },
            refused(12, FailReason::NotEligible),
        ),
        blocked(
            "EffectDigivolveFromTrash (printed cost) — the target is the opponent's Digimon",
            |g| {
                g.players[0].trash = vec!["T-LV4".into()];
                opponent_fill(g);
            },
            crate::OpData::EffectDigivolveFromTrash {
                controller: 0,
                target: 12,
                trash_index: 0,
                payment: Payment::PrintedCost { discount: 1 },
                requirements: RequirementMode::RESPECT,
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            },
            refused(12, FailReason::NotEligible),
        ),
        blocked(
            "DnaDigivolve — one source is the opponent's Digimon",
            |g| {
                g.players[0].hand = vec!["T-DNA".into()];
                opponent_fill(g);
            },
            crate::OpData::DnaDigivolve {
                hand_idx: 0,
                sources: [2, 12],
                then: None,
            },
            refused(2, FailReason::NotEligible),
        ),
        blocked(
            "DnaDigivolveFromTrash — one source is the opponent's Digimon",
            |g| {
                g.players[0].trash = vec!["T-DNA".into()];
                opponent_fill(g);
            },
            crate::OpData::DnaDigivolveFromTrash {
                trash_idx: 0,
                sources: [2, 12],
            },
            refused(2, FailReason::NotEligible),
        ),
        blocked(
            "SpiritEvolveByEffect — the Tamer is the opponent's",
            |g| {
                g.players[0].hand = vec!["T-SPIRIT".into()];
                opponent_tamer_with(g, &[]);
            },
            crate::OpData::SpiritEvolveByEffect {
                controller: 0,
                target: 11,
                hand_index: 0,
            },
            refused(11, FailReason::NotEligible),
        ),
        blocked(
            "AppFusionByEffect — the target is the opponent's Digimon",
            |g| {
                g.players[0].hand = vec!["T-APP".into()];
                opponent_fill(g);
                g.players[1]
                    .battle
                    .iter_mut()
                    .find(|i| i.iid == 12)
                    .unwrap()
                    .links = vec!["T-LINK".into()];
            },
            crate::OpData::AppFusionByEffect {
                player: 0,
                target: 12,
                source: AppFuseSource::Hand(0),
                link_from: 12,
            },
            refused(12, FailReason::NotEligible),
        ),
        blocked(
            "PlaceTrashCardUnderTamer — the Tamer is the opponent's",
            |g| {
                opponent_tamer_with(g, &[]);
                g.players[0].trash = vec!["T-FILL".into()];
            },
            crate::OpData::PlaceTrashCardUnderTamer {
                player: 0,
                trash_index: 0,
                tamer: 11,
            },
            refused(11, FailReason::NotEligible),
        ),
        blocked(
            "StagePlayUnderTamerCards — the Tamer is the opponent's",
            |g| opponent_tamer_with(g, &["T-FILL"]),
            crate::OpData::StagePlayUnderTamerCards {
                order: PlacementOrder::Choose,
                player: 0,
                sources: vec![(11, 0)]
                    .into_iter()
                    .map(|(host, position)| {
                        crate::SelectedUnderCardData::test_selected(host, position)
                    })
                    .collect(),
            },
            refused(11, FailReason::NotEligible),
        ),
    ]
}

// ── sim/digivolve.rs ──

fn digivolve_blocked() -> Vec<Blocked> {
    vec![
        blocked(
            "DigivolveFromTrash — the breeding lock (BT13-007) bars every digivolution",
            |g| {
                g.players[0].trash = vec!["T-LV4".into()];
                breeding_lock(g);
            },
            crate::OpData::EffectDigivolveFromTrash {
                target: 2,
                trash_index: 0,
                payment: Payment::Specified(3),
                controller: 0,
                requirements: RequirementMode::IGNORE_ALL,
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            },
            refused(2, FailReason::Prohibited),
        ),
        blocked(
            "EffectDigivolveFromTrash (printed cost) — the breeding lock (BT13-007)",
            |g| {
                g.players[0].trash = vec!["T-LV4".into()];
                breeding_lock(g);
            },
            crate::OpData::EffectDigivolveFromTrash {
                controller: 0,
                target: 2,
                trash_index: 0,
                payment: Payment::PrintedCost { discount: 1 },
                requirements: RequirementMode::RESPECT,
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            },
            refused(2, FailReason::Prohibited),
        ),
        blocked(
            "EffectDigivolveFromTrash — waiver does not ignore requirements",
            |g| g.players[0].trash = vec!["T-LV4B".into()],
            crate::OpData::EffectDigivolveFromTrash {
                controller: 0,
                target: 2,
                trash_index: 0,
                payment: Payment::WithoutPaying,
                requirements: RequirementMode::RESPECT,
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            },
            refused(2, FailReason::NotEligible),
        ),
        blocked(
            "EffectDigivolveFromTrash — source lock",
            |g| {
                g.players[0].trash = vec!["T-LV4".into()];
                cant_digivolve(g, 2);
            },
            crate::OpData::EffectDigivolveFromTrash {
                controller: 0,
                target: 2,
                trash_index: 0,
                payment: Payment::WithoutPaying,
                requirements: RequirementMode::RESPECT,
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            },
            refused(2, FailReason::Prohibited),
        ),
        blocked(
            "EffectDigivolveFromTrash (printed cost) — no printed line accepts the source (§8-1)",
            |g| g.players[0].trash = vec!["T-LV4B".into()],
            crate::OpData::EffectDigivolveFromTrash {
                controller: 0,
                target: 2,
                trash_index: 0,
                payment: Payment::PrintedCost { discount: 1 },
                requirements: RequirementMode::RESPECT,
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            },
            refused(2, FailReason::NotEligible),
        ),
        blocked(
            "DigivolveFromHand — a `can't digivolve` restriction on the source (ST17-08)",
            |g| {
                g.players[0].hand = vec!["T-LV4".into()];
                cant_digivolve(g, 2);
            },
            crate::OpData::EffectDigivolveFromHand {
                target: 2,
                hand_index: 0,
                payment: Payment::Specified(2),
                controller: 0,
                requirements: RequirementMode::IGNORE_ALL,
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            },
            refused(2, FailReason::Prohibited),
        ),
        blocked(
            "DigivolveFromUnderTamer — the Tamer is not on the board",
            |_| {},
            crate::OpData::DigivolveFromUnderTamer {
                target: 2,
                card: crate::SelectedUnderCardData::test_selected(99, 0),
                payment: Payment::Specified(2),
            },
            refused(99, FailReason::Gone),
        ),
        blocked(
            "EffectDigivolveFromHand — no printed line accepts the source (§8-1)",
            |g| g.players[0].hand = vec!["T-LV4B".into()],
            crate::OpData::EffectDigivolveFromHand {
                controller: 0,
                target: 2,
                hand_index: 0,
                payment: Payment::WithoutPaying,
                requirements: RequirementMode::RESPECT,
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            },
            refused(2, FailReason::NotEligible),
        ),
        blocked(
            "EffectDigivolveFromTrash — no printed line accepts the source (§8-1)",
            |g| g.players[0].trash = vec!["T-LV4B".into()],
            crate::OpData::EffectDigivolveFromTrash {
                controller: 0,
                target: 2,
                trash_index: 0,
                payment: Payment::WithoutPaying,
                requirements: RequirementMode::RESPECT,
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            },
            refused(2, FailReason::NotEligible),
        ),
        blocked(
            "EffectDigivolveFromHand — no matching requirement",
            |g| g.players[0].hand = vec!["T-LV4B".into()],
            crate::OpData::EffectDigivolveFromHand {
                controller: 0,
                target: 2,
                hand_index: 0,
                payment: Payment::WithoutPaying,
                requirements: RequirementMode::RESPECT,
                lines: LineScope::StandardActionRoutes,
                line_cost_cap: None,
            },
            refused(2, FailReason::NotEligible),
        ),
        blocked(
            "EffectDigivolveFromHand — source lock",
            |g| {
                g.players[0].hand = vec!["T-LV4".into()];
                cant_digivolve(g, 2);
            },
            crate::OpData::EffectDigivolveFromHand {
                controller: 0,
                target: 2,
                hand_index: 0,
                payment: Payment::WithoutPaying,
                requirements: RequirementMode::RESPECT,
                lines: LineScope::StandardActionRoutes,
                line_cost_cap: None,
            },
            refused(2, FailReason::Prohibited),
        ),
        blocked(
            "EffectDigivolveFromHand printed scope — no printed source requirement",
            |g| g.players[0].hand = vec!["T-LV4B".into()],
            crate::OpData::EffectDigivolveFromHand {
                controller: 0,
                target: 2,
                hand_index: 0,
                payment: Payment::WithoutPaying,
                requirements: RequirementMode::RESPECT,
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            },
            refused(2, FailReason::NotEligible),
        ),
        blocked(
            "EffectDigivolveFromHand printed scope — source lock",
            |g| {
                g.players[0].hand = vec!["T-LV4".into()];
                cant_digivolve(g, 2);
            },
            crate::OpData::EffectDigivolveFromHand {
                controller: 0,
                target: 2,
                hand_index: 0,
                payment: Payment::WithoutPaying,
                requirements: RequirementMode::RESPECT,
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            },
            refused(2, FailReason::Prohibited),
        ),
        blocked(
            "EffectDigivolveFromHand (standard routes) — no printed line accepts the source (§8-1)",
            |g| g.players[0].hand = vec!["T-LV4B".into()],
            crate::OpData::EffectDigivolveFromHand {
                controller: 0,
                target: 2,
                hand_index: 0,
                payment: Payment::FULL,
                requirements: RequirementMode::RESPECT,
                lines: LineScope::StandardActionRoutes,
                line_cost_cap: None,
            },
            refused(2, FailReason::NotEligible),
        ),
        blocked(
            "DigivolveFromSecurity — the security slot is empty",
            |_| {},
            crate::OpData::DigivolveFromSecurity {
                target: 2,
                sec_index: 0,
                payment: Payment::WithoutPaying,
            },
            refused(2, FailReason::NothingToPlace),
        ),
        blocked(
            "AppFusionByEffect — the target can't digivolve (ST17-08)",
            |g| {
                g.players[0].hand = vec!["T-APP".into()];
                g.players[0].battle[1].links = vec!["T-LINK".into()];
                cant_digivolve(g, 2);
            },
            crate::OpData::AppFusionByEffect {
                player: 0,
                target: 2,
                source: AppFuseSource::Hand(0),
                link_from: 2,
            },
            refused(2, FailReason::NotEligible),
        ),
        blocked(
            "SpiritEvolveByEffect — the target is not a Tamer (§8-1)",
            |g| g.players[0].hand = vec!["T-SPIRIT".into()],
            crate::OpData::SpiritEvolveByEffect {
                controller: 0,
                target: 2,
                hand_index: 0,
            },
            refused(2, FailReason::NotEligible),
        ),
        blocked(
            "BlastDigivolve — the breeding lock (BT13-007)",
            |g| {
                g.players[0].hand = vec!["T-LV4".into()];
                breeding_lock(g);
            },
            crate::OpData::BlastDigivolve {
                target: 2,
                hand_index: 0,
                payment: Payment::WithoutPaying,
            },
            refused(2, FailReason::Prohibited),
        ),
        blocked(
            "BlastDnaDigivolve — the field source can't digivolve (ST17-08)",
            |g| {
                g.players[0].hand = vec!["T-DNA".into(), "T-FILL".into()];
                cant_digivolve(g, 2);
            },
            crate::OpData::BlastDnaDigivolve {
                hand_index: 0,
                field_source: 2,
                hand_source: 1,
            },
            refused(2, FailReason::Prohibited),
        ),
        blocked(
            "DnaDigivolve — the two sources are the same Digimon (§8-2)",
            |g| g.players[0].hand = vec!["T-DNA".into()],
            crate::OpData::DnaDigivolve {
                hand_idx: 0,
                sources: [2, 2],
                then: None,
            },
            refused(2, FailReason::NotEligible),
        ),
        blocked(
            "DnaDigivolveFromTrash — the breeding lock (BT13-007, Q2259)",
            |g| {
                g.players[0].trash = vec!["T-DNA".into()];
                g.players[0].battle.push(inst(5, &["T-FILL"]));
                breeding_lock(g);
            },
            crate::OpData::DnaDigivolveFromTrash {
                trash_idx: 0,
                sources: [2, 5],
            },
            refused(2, FailReason::Prohibited),
        ),
        blocked(
            "DnaDigivolveMixedZone — a field source that is not on the board",
            |g| {
                g.players[0].hand = vec!["T-DNA".into()];
                g.players[0].trash = vec!["T-FILL".into()];
            },
            crate::OpData::DnaDigivolveMixedZone {
                hand_index: 0,
                sources: [
                    crate::DnaSourceData::Field(99),
                    crate::DnaSourceData::Trash(0),
                ],
            },
            refused(99, FailReason::NotEligible),
        ),
    ]
}

fn digivolve_working() -> Vec<Working> {
    vec![
        working(
            "EffectDigivolveFromTrash",
            |g| g.players[0].trash = vec!["T-LV4".into()],
            crate::OpData::EffectDigivolveFromTrash {
                controller: 0,
                target: 2,
                trash_index: 0,
                payment: Payment::WithoutPaying,
                requirements: RequirementMode::RESPECT,
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            },
        ),
        working(
            "DigivolveFromTrash",
            |g| g.players[0].trash = vec!["T-LV4".into()],
            crate::OpData::EffectDigivolveFromTrash {
                target: 2,
                trash_index: 0,
                payment: Payment::Specified(3),
                controller: 0,
                requirements: RequirementMode::IGNORE_ALL,
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            },
        ),
        working(
            "EffectDigivolveFromTrash (printed cost)",
            |g| g.players[0].trash = vec!["T-LV4".into()],
            crate::OpData::EffectDigivolveFromTrash {
                controller: 0,
                target: 2,
                trash_index: 0,
                payment: Payment::PrintedCost { discount: 1 },
                requirements: RequirementMode::RESPECT,
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            },
        ),
        working(
            "DigivolveFromHand",
            |g| g.players[0].hand = vec!["T-LV4".into()],
            crate::OpData::EffectDigivolveFromHand {
                target: 2,
                hand_index: 0,
                payment: Payment::Specified(2),
                controller: 0,
                requirements: RequirementMode::IGNORE_ALL,
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            },
        ),
        working(
            "DigivolveFromUnderTamer",
            |g| g.players[0].battle.push(inst(3, &["T-LV4", "T-TAMER"])),
            crate::OpData::DigivolveFromUnderTamer {
                target: 2,
                card: crate::SelectedUnderCardData::test_selected(3, 0),
                payment: Payment::Specified(2),
            },
        ),
        working(
            "EffectDigivolveFromHand",
            |g| g.players[0].hand = vec!["T-LV4".into()],
            crate::OpData::EffectDigivolveFromHand {
                controller: 0,
                target: 2,
                hand_index: 0,
                payment: Payment::WithoutPaying,
                requirements: RequirementMode::RESPECT,
                lines: LineScope::StandardActionRoutes,
                line_cost_cap: None,
            },
        ),
        working(
            "EffectDigivolveFromHand (standard routes)",
            |g| g.players[0].hand = vec!["T-LV4".into()],
            crate::OpData::EffectDigivolveFromHand {
                controller: 0,
                target: 2,
                hand_index: 0,
                payment: Payment::FULL,
                requirements: RequirementMode::RESPECT,
                lines: LineScope::StandardActionRoutes,
                line_cost_cap: None,
            },
        ),
        working(
            "DigivolveFromSecurity",
            |g| g.players[0].security = vec![SecCard::down("T-LV4".into())],
            crate::OpData::DigivolveFromSecurity {
                target: 2,
                sec_index: 0,
                payment: Payment::WithoutPaying,
            },
        ),
        working(
            "AppFusionByEffect",
            |g| {
                g.players[0].hand = vec!["T-APP".into()];
                g.players[0].battle[1].links = vec!["T-LINK".into()];
            },
            crate::OpData::AppFusionByEffect {
                player: 0,
                target: 2,
                source: AppFuseSource::Hand(0),
                link_from: 2,
            },
        ),
        working(
            "SpiritEvolveByEffect",
            |g| {
                g.players[0].hand = vec!["T-SPIRIT".into()];
                g.players[0].battle.push(inst(3, &["T-TAMER"]));
            },
            crate::OpData::SpiritEvolveByEffect {
                controller: 0,
                target: 3,
                hand_index: 0,
            },
        ),
        working(
            "BlastDigivolve",
            |g| g.players[0].hand = vec!["T-LV4".into()],
            crate::OpData::BlastDigivolve {
                target: 2,
                hand_index: 0,
                payment: Payment::WithoutPaying,
            },
        ),
        working(
            "BlastDnaDigivolve",
            |g| g.players[0].hand = vec!["T-DNA".into(), "T-FILL".into()],
            crate::OpData::BlastDnaDigivolve {
                hand_index: 0,
                field_source: 2,
                hand_source: 1,
            },
        ),
        working(
            "DnaDigivolve",
            |g| {
                g.players[0].hand = vec!["T-DNA".into()];
                g.players[0].battle.push(inst(5, &["T-FILL"]));
            },
            crate::OpData::DnaDigivolve {
                hand_idx: 0,
                sources: [2, 5],
                then: None,
            },
        ),
        working(
            "DnaDigivolveFromTrash",
            |g| {
                g.players[0].trash = vec!["T-DNA".into()];
                g.players[0].battle.push(inst(5, &["T-FILL"]));
            },
            crate::OpData::DnaDigivolveFromTrash {
                trash_idx: 0,
                sources: [2, 5],
            },
        ),
        working(
            "DnaDigivolveMixedZone",
            |g| {
                g.players[0].hand = vec!["T-DNA".into()];
                g.players[0].trash = vec!["T-FILL".into()];
            },
            crate::OpData::DnaDigivolveMixedZone {
                hand_index: 0,
                sources: [
                    crate::DnaSourceData::Field(2),
                    crate::DnaSourceData::Trash(0),
                ],
            },
        ),
    ]
}

// ── sim/under_cards.rs, sim/xros_link.rs, sim/play.rs, sim/deletion.rs, sim/ops.rs ──

fn pile_blocked() -> Vec<Blocked> {
    vec![
        blocked(
            "TrashOptionInBattle — the instance is not on the board",
            |_| {},
            crate::OpData::TrashOptionInBattle { iid: 99 },
            refused(99, FailReason::Gone),
        ),
        blocked(
            "SaveDigivolutionCardsUnderTamer — the source has no digivolution card",
            |g| tamer_with(g, &[]),
            crate::OpData::SaveDigivolutionCardsUnderTamer {
                order: PlacementOrder::Choose,
                from: 2,
                tamer: 3,
                cards: crate::UnderCardSetData::Chosen(
                    vec![0]
                        .into_iter()
                        .map(|position| crate::SelectedUnderCardData::test_selected(2, position))
                        .collect(),
                ),
            },
            refused(2, FailReason::NothingToActOn),
        ),
        blocked(
            "PlaceUnderTamerFromHand — the hand slot is empty",
            |g| tamer_with(g, &[]),
            crate::OpData::PlaceUnderTamerFromHand {
                tamer: 3,
                hand_indices: vec![0],
            },
            refused(3, FailReason::NothingToPlace),
        ),
        blocked(
            "PlaceUnderTamerFacedownFromHand — the hand slot is empty",
            |g| tamer_with(g, &[]),
            crate::OpData::PlaceUnderTamerFacedownFromHand {
                tamer: 3,
                hand_idx: 0,
            },
            refused(3, FailReason::NothingToPlace),
        ),
        blocked(
            "PlaceUnderTamerFacedownFromDeckTop — the deck is empty",
            |g| {
                tamer_with(g, &[]);
                g.players[0].deck.clear();
            },
            crate::OpData::PlaceUnderTamerFacedownFromDeckTop { tamer: 3 },
            refused(3, FailReason::NothingToPlace),
        ),
        blocked(
            "MoveThisBattleCardUnderTamerFacedown — the source is a Digimon, not an Option",
            |g| tamer_with(g, &[]),
            crate::OpData::MoveThisBattleCardUnderTamerFacedown { iid: 2, tamer: 3 },
            refused(2, FailReason::NotEligible),
        ),
        blocked(
            "TrashUnderTamerFacedownBottom — the face-down store is empty",
            |g| tamer_with(g, &[]),
            crate::OpData::TrashUnderTamerFacedownBottom { tamer: 3 },
            refused(3, FailReason::NothingToPlace),
        ),
        blocked(
            "PlaceFacedownAsDigivolution — the deck is empty",
            |g| g.players[0].deck.clear(),
            crate::OpData::PlaceFacedownAsDigivolution {
                player: 0,
                host: 2,
                source: FacedownSource::DeckTop,
            },
            refused(2, FailReason::NothingToPlace),
        ),
        blocked(
            "TrashBottomFacedownDigivolution — the face-down pile is empty",
            |_| {},
            crate::OpData::TrashBottomFacedownDigivolution { iid: 2 },
            refused(2, FailReason::NothingToActOn),
        ),
        blocked(
            "PlayUnderCardAsDigimon — the host has no digivolution card",
            |_| {},
            crate::OpData::PlayUnderCardAsDigimon {
                card: crate::SelectedUnderCardData::test_selected(2, 0),
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
            },
            refused(2, FailReason::NothingToActOn),
        ),
        blocked(
            "PlayUnderCardAsTamer — the digivolution card is not a Tamer (§16-28)",
            |g| stacked(g, "T-LV4"),
            crate::OpData::PlayUnderCardAsTamer {
                card: crate::SelectedUnderCardData::test_selected(2, 0),
                payment: Payment::WithoutPaying,
            },
            refused(2, FailReason::NotEligible),
        ),
        blocked(
            "PlayUnderCardAsTamer — the controller can't play Tamers by effects (Q6245)",
            |g| {
                stacked(g, "T-TAMER");
                g.cant_play_tamer_by_effect = Some(0);
            },
            crate::OpData::PlayUnderCardAsTamer {
                card: crate::SelectedUnderCardData::test_selected(2, 0),
                payment: Payment::WithoutPaying,
            },
            refused_none(FailReason::PlayerLocked),
        ),
        blocked(
            "PlaceOwnTopStackAsBottomDigivolution — a lone card has nothing beneath to keep",
            |_| {},
            crate::OpData::PlaceOwnTopStackAsBottomDigivolution { iid: 2 },
            refused(2, FailReason::NothingToActOn),
        ),
        blocked(
            "ReturnDigivolutionCardToHand — the host has no digivolution card",
            |_| {},
            crate::OpData::ReturnDigivolutionCardToHand {
                card: crate::SelectedUnderCardData::test_selected(2, 0),
                to_deck_bottom: false,
            },
            refused(2, FailReason::NothingToActOn),
        ),
        blocked(
            "PlayUnderTamerCardAsDigimon — nothing is stored under the Tamer",
            |g| tamer_with(g, &[]),
            crate::OpData::PlayUnderTamerCardAsDigimon {
                card: crate::SelectedUnderCardData::test_selected(3, 0),
            },
            refused(3, FailReason::NothingToPlace),
        ),
        blocked(
            "PlaceUnderTamerStackCardUnderDigimon — nothing is stored under the Tamer",
            |g| tamer_with(g, &[]),
            crate::OpData::PlaceUnderTamerStackCardUnderDigimon {
                card: crate::SelectedUnderCardData::test_selected(3, 0),
                dest_host: 2,
                bottom: true,
            },
            refused(3, FailReason::NothingToPlace),
        ),
        blocked(
            "StagePlayUnderTamerCards — nothing is stored under the Tamer",
            |g| tamer_with(g, &[]),
            crate::OpData::StagePlayUnderTamerCards {
                order: PlacementOrder::Choose,
                player: 0,
                sources: vec![(3, 0)]
                    .into_iter()
                    .map(|(host, position)| {
                        crate::SelectedUnderCardData::test_selected(host, position)
                    })
                    .collect(),
            },
            refused(3, FailReason::NothingToPlace),
        ),
        blocked(
            "StagePlayBattleCardUnder — the source is not on the board",
            |_| {},
            crate::OpData::StagePlayBattleCardUnder { source: 99 },
            refused(99, FailReason::Gone),
        ),
        blocked(
            "StagePlayTrashCardsUnder — the trash slot is empty",
            |_| {},
            crate::OpData::StagePlayTrashCardsUnder {
                player: 0,
                indices: vec![0],
            },
            refused_none(FailReason::Gone),
        ),
        blocked(
            "StagePlaySecurityCardsUnder — the security slot is empty",
            |_| {},
            crate::OpData::StagePlaySecurityCardsUnder {
                order: PlacementOrder::Choose,
                player: 0,
                indices: vec![0],
            },
            refused_none(FailReason::Gone),
        ),
        blocked(
            "PlaceTrashCardUnderTamer — the trash slot is empty",
            |g| tamer_with(g, &[]),
            crate::OpData::PlaceTrashCardUnderTamer {
                player: 0,
                trash_index: 0,
                tamer: 3,
            },
            refused(3, FailReason::NothingToPlace),
        ),
        blocked(
            "RevealEggDeckTopUnderHost — the Digi-Egg deck is empty",
            |_| {},
            crate::OpData::RevealEggDeckTopUnderHost { host: 2 },
            refused(2, FailReason::NothingToPlace),
        ),
        blocked(
            "PlaceEggDeckTopAsTopDigivolution — the Digi-Egg deck is empty",
            |_| {},
            crate::OpData::PlaceEggDeckTopAsTopDigivolution {
                host: 2,
                egg: InspectedEgg {
                    owner: 0,
                    reference: crate::CardRefId {
                        cid: crate::internals::card_instance::Cid(900),
                        generation: 0,
                    },
                },
            },
            refused(2, FailReason::NothingToPlace),
        ),
        blocked(
            "PlayUpToNNamedFromDigivolution — no digivolution card of that name (Q4860)",
            |_| {},
            crate::OpData::PlayUpToNNamedFromDigivolution {
                host: 2,
                name: "Fillmon".into(),
                count: 1,
                optional: false,
                pick: NAMED_PICK.clone(),
            },
            refused(2, FailReason::NothingToActOn),
        ),
        blocked(
            "MoveNamedDigivolutionCardToHostBottom — no digivolution card of that name",
            |g| g.players[0].battle.push(inst(4, &["T-LV4"])),
            crate::OpData::MoveNamedDigivolutionCardToHostBottom {
                from_host: 2,
                name: "Fillmon".into(),
                to_host: 4,
                pick: NAMED_PICK.clone(),
            },
            refused(2, FailReason::NothingToActOn),
        ),
        blocked(
            "ReturnTopOfStackToHand — a lone card has nothing beneath to keep",
            |_| {},
            crate::OpData::ReturnTopOfStackToHand { iid: 2 },
            refused(2, FailReason::NothingToActOn),
        ),
        blocked(
            "TrashBreedingDigimon — the instance is in the battle area, not breeding",
            |_| {},
            crate::OpData::TrashBreedingDigimon { iid: 2 },
            refused(2, FailReason::NotEligible),
        ),
        blocked(
            "TrashLinks — the host has no link card",
            |_| {},
            crate::OpData::TrashLinks {
                iid: 2,
                amount: LinkTrashAmount::Exact(1),
                picked: false,
            },
            refused(2, FailReason::NothingToPlace),
        ),
        blocked(
            "TrashLinks — All on a host with no link card",
            |_| {},
            crate::OpData::TrashLinks {
                iid: 2,
                amount: LinkTrashAmount::All,
                picked: false,
            },
            refused(2, FailReason::NothingToPlace),
        ),
        blocked(
            "TrashLinkAt — the host has no link card",
            |_| {},
            crate::OpData::TrashLinkAt { iid: 2, index: 0 },
            refused(2, FailReason::NothingToPlace),
        ),
        blocked(
            "PlaceLinkCardUnder — the host has no link card",
            |_| {},
            crate::OpData::PlaceLinkCardUnder {
                iid: 2,
                picked: false,
            },
            refused(2, FailReason::NothingToPlace),
        ),
        blocked(
            "PlayLinkCardAsDigimon — the link card is an Option, not a Digimon card (ruling ㉞)",
            |g| linked(g, &["T-OPT"]),
            crate::OpData::PlayLinkCardAsDigimon {
                host: 2,
                link_index: 0,
            },
            refused(2, FailReason::NotEligible),
        ),
        blocked(
            "LinkCard — the hand slot is empty",
            |_| {},
            crate::OpData::LinkCard {
                host: 2,
                source: crate::LinkCardSourceData::Hand(0),
                discount: 0,
            },
            refused(2, FailReason::NothingToPlace),
        ),
        blocked(
            "DigiXrosFromTrash — the trash slot is empty",
            |g| g.players[0].hand = vec!["T-FILL".into()],
            crate::OpData::DigiXrosFromTrash {
                player: 0,
                trash_idx: 0,
                materials: vec![crate::XrosMaterialData::Hand(0)],
            },
            refused_none(FailReason::Gone),
        ),
        blocked(
            "UseOptionFree — the hand slot is empty",
            |_| {},
            crate::OpData::UseOptionFree {
                player: 0,
                source: crate::OptionUseSourceData::Hand(0),
                payment: Payment::WithoutPaying,
                used_to_security: false,
                waive_color: false,
            },
            refused_none(FailReason::Gone),
        ),
        blocked(
            "ActivateOptionSideMain — the card has no Option side",
            |_| {},
            crate::OpData::ActivateOptionSideMain {
                card: "T-FILL".into(),
            },
            refused_none(FailReason::NotEligible),
        ),
        blocked(
            "PlaceOptionFromTrashInBattle — the trash slot is empty",
            |_| {},
            crate::OpData::PlaceOptionFromTrashInBattle {
                player: 0,
                index: 0,
            },
            refused_none(FailReason::Gone),
        ),
        blocked(
            "PlaceOptionFromHandInBattle — the hand slot is empty",
            |_| {},
            crate::OpData::PlaceOptionFromHandInBattle {
                player: 0,
                hand_index: 0,
            },
            refused_none(FailReason::Gone),
        ),
        blocked(
            "PlaceUnderOptionInBattle — the host has no digivolution card",
            |_| {},
            crate::OpData::PlaceUnderOptionInBattle {
                card: crate::SelectedUnderCardData::test_selected(2, 0),
            },
            refused(2, FailReason::NothingToActOn),
        ),
        blocked(
            "CreateToken — the DP-threshold play lock (BT14-017, Q2381)",
            |g| g.cant_play_digimon_under_dp_by_effect = Some((0, 3000)),
            crate::OpData::CreateToken {
                player: 0,
                token: "T-TOKEN".into(),
                count: 1,
            },
            refused_none(FailReason::PlayerLocked),
        ),
    ]
}

fn pile_working() -> Vec<Working> {
    vec![
        working(
            "TrashOptionInBattle",
            |g| {
                g.players[0]
                    .battle
                    .push(inst(6, &["T-OPT"]).with_effect_placement())
            },
            crate::OpData::TrashOptionInBattle { iid: 6 },
        ),
        working(
            "SaveDigivolutionCardsUnderTamer",
            |g| {
                tamer_with(g, &[]);
                stacked(g, "T-LV4");
            },
            crate::OpData::SaveDigivolutionCardsUnderTamer {
                order: PlacementOrder::Choose,
                from: 2,
                tamer: 3,
                cards: crate::UnderCardSetData::Chosen(
                    vec![0]
                        .into_iter()
                        .map(|position| crate::SelectedUnderCardData::test_selected(2, position))
                        .collect(),
                ),
            },
        ),
        working(
            "PlaceUnderTamerFromHand",
            |g| {
                tamer_with(g, &[]);
                g.players[0].hand = vec!["T-FILL".into()];
            },
            crate::OpData::PlaceUnderTamerFromHand {
                tamer: 3,
                hand_indices: vec![0],
            },
        ),
        working(
            "PlaceUnderTamerFacedownFromHand",
            |g| {
                tamer_with(g, &[]);
                g.players[0].hand = vec!["T-FILL".into()];
            },
            crate::OpData::PlaceUnderTamerFacedownFromHand {
                tamer: 3,
                hand_idx: 0,
            },
        ),
        working(
            "PlaceUnderTamerFacedownFromDeckTop",
            |g| tamer_with(g, &[]),
            crate::OpData::PlaceUnderTamerFacedownFromDeckTop { tamer: 3 },
        ),
        working(
            "MoveThisBattleCardUnderTamerFacedown",
            |g| {
                tamer_with(g, &[]);
                g.players[0]
                    .battle
                    .push(inst(6, &["T-OPT"]).with_effect_placement());
            },
            crate::OpData::MoveThisBattleCardUnderTamerFacedown { iid: 6, tamer: 3 },
        ),
        working(
            "TrashUnderTamerFacedownBottom",
            |g| {
                tamer_with(g, &[]);
                for i in g.players[0].battle.iter_mut() {
                    if i.iid == 3 {
                        i.set_stored_facedown(vec!["T-FILL".into()]);
                    }
                }
            },
            crate::OpData::TrashUnderTamerFacedownBottom { tamer: 3 },
        ),
        working(
            "PlaceFacedownAsDigivolution",
            |_| {},
            crate::OpData::PlaceFacedownAsDigivolution {
                player: 0,
                host: 2,
                source: FacedownSource::DeckTop,
            },
        ),
        working(
            "TrashBottomFacedownDigivolution",
            |g| {
                for i in g.players[0].battle.iter_mut() {
                    if i.iid == 2 {
                        i.set_facedown_digivolution(vec!["T-FILL".into()]);
                    }
                }
            },
            crate::OpData::TrashBottomFacedownDigivolution { iid: 2 },
        ),
        working(
            "PlayUnderCardAsDigimon",
            |g| stacked(g, "T-LV4"),
            crate::OpData::PlayUnderCardAsDigimon {
                card: crate::SelectedUnderCardData::test_selected(2, 0),
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
            },
        ),
        working(
            "PlayUnderCardAsTamer",
            |g| stacked(g, "T-TAMER"),
            crate::OpData::PlayUnderCardAsTamer {
                card: crate::SelectedUnderCardData::test_selected(2, 0),
                payment: Payment::WithoutPaying,
            },
        ),
        working(
            "PlaceOwnTopStackAsBottomDigivolution",
            |g| stacked(g, "T-LV4"),
            crate::OpData::PlaceOwnTopStackAsBottomDigivolution { iid: 2 },
        ),
        working(
            "ReturnDigivolutionCardToHand",
            |g| stacked(g, "T-LV4"),
            crate::OpData::ReturnDigivolutionCardToHand {
                card: crate::SelectedUnderCardData::test_selected(2, 0),
                to_deck_bottom: false,
            },
        ),
        working(
            "PlayUnderTamerCardAsDigimon",
            |g| tamer_with(g, &["T-FILL"]),
            crate::OpData::PlayUnderTamerCardAsDigimon {
                card: crate::SelectedUnderCardData::test_selected(3, 0),
            },
        ),
        working(
            "PlaceUnderTamerStackCardUnderDigimon",
            |g| tamer_with(g, &["T-FILL"]),
            crate::OpData::PlaceUnderTamerStackCardUnderDigimon {
                card: crate::SelectedUnderCardData::test_selected(3, 0),
                dest_host: 2,
                bottom: true,
            },
        ),
        working(
            "StagePlayUnderTamerCards",
            |g| tamer_with(g, &["T-FILL"]),
            crate::OpData::StagePlayUnderTamerCards {
                order: PlacementOrder::Choose,
                player: 0,
                sources: vec![(3, 0)]
                    .into_iter()
                    .map(|(host, position)| {
                        crate::SelectedUnderCardData::test_selected(host, position)
                    })
                    .collect(),
            },
        ),
        working(
            "StagePlayBattleCardUnder",
            |_| {},
            crate::OpData::StagePlayBattleCardUnder { source: 2 },
        ),
        working(
            "StagePlayTrashCardsUnder",
            |g| g.players[0].trash = vec!["T-FILL".into()],
            crate::OpData::StagePlayTrashCardsUnder {
                player: 0,
                indices: vec![0],
            },
        ),
        working(
            "StagePlaySecurityCardsUnder",
            |g| g.players[0].security = vec![SecCard::down("T-FILL".into())],
            crate::OpData::StagePlaySecurityCardsUnder {
                order: PlacementOrder::Choose,
                player: 0,
                indices: vec![0],
            },
        ),
        working(
            "PlaceTrashCardUnderTamer",
            |g| {
                tamer_with(g, &[]);
                g.players[0].trash = vec!["T-FILL".into()];
            },
            crate::OpData::PlaceTrashCardUnderTamer {
                player: 0,
                trash_index: 0,
                tamer: 3,
            },
        ),
        working(
            "RevealEggDeckTopUnderHost",
            |g| g.players[0].egg_deck = vec!["T-EGG".into()],
            crate::OpData::RevealEggDeckTopUnderHost { host: 2 },
        ),
        working(
            "PlaceEggDeckTopAsTopDigivolution",
            |g| {
                let mut egg = crate::CardInstance::new("T-EGG");
                egg.identity.cid = crate::internals::card_instance::Cid(900);
                g.players[0].egg_deck = vec![egg];
            },
            crate::OpData::PlaceEggDeckTopAsTopDigivolution {
                host: 2,
                egg: InspectedEgg {
                    owner: 0,
                    reference: crate::CardRefId {
                        cid: crate::internals::card_instance::Cid(900),
                        generation: 0,
                    },
                },
            },
        ),
        working(
            "PlayUpToNNamedFromDigivolution",
            |g| stacked(g, "T-FILL"),
            crate::OpData::PlayUpToNNamedFromDigivolution {
                host: 2,
                name: "Fillmon".into(),
                count: 1,
                optional: false,
                pick: NAMED_PICK.clone(),
            },
        ),
        working(
            "MoveNamedDigivolutionCardToHostBottom",
            |g| {
                stacked(g, "T-FILL");
                g.players[0].battle.push(inst(4, &["T-LV4"]));
            },
            crate::OpData::MoveNamedDigivolutionCardToHostBottom {
                from_host: 2,
                name: "Fillmon".into(),
                to_host: 4,
                pick: NAMED_PICK.clone(),
            },
        ),
        working(
            "ReturnTopOfStackToHand",
            |g| stacked(g, "T-LV4"),
            crate::OpData::ReturnTopOfStackToHand { iid: 2 },
        ),
        working(
            "TrashBreedingDigimon",
            |g| g.players[0].breeding.push(inst(20, &["T-EGG"])),
            crate::OpData::TrashBreedingDigimon { iid: 20 },
        ),
        working(
            "TrashLinks",
            |g| linked(g, &["T-LINK"]),
            crate::OpData::TrashLinks {
                iid: 2,
                amount: LinkTrashAmount::Exact(1),
                picked: false,
            },
        ),
        working(
            "TrashLinkAt",
            |g| linked(g, &["T-LINK"]),
            crate::OpData::TrashLinkAt { iid: 2, index: 0 },
        ),
        working(
            "PlaceLinkCardUnder",
            |g| linked(g, &["T-LINK"]),
            crate::OpData::PlaceLinkCardUnder {
                iid: 2,
                picked: false,
            },
        ),
        working(
            "PlayLinkCardAsDigimon",
            |g| linked(g, &["T-LINK"]),
            crate::OpData::PlayLinkCardAsDigimon {
                host: 2,
                link_index: 0,
            },
        ),
        working(
            "LinkCard",
            |g| g.players[0].hand = vec!["T-LINKR".into()],
            crate::OpData::LinkCard {
                host: 2,
                source: crate::LinkCardSourceData::Hand(0),
                discount: 0,
            },
        ),
        working(
            "DigiXrosFromTrash",
            |g| {
                g.players[0].trash = vec!["T-XROS".into()];
                g.players[0].hand = vec!["T-FILL".into()];
            },
            crate::OpData::DigiXrosFromTrash {
                player: 0,
                trash_idx: 0,
                materials: vec![crate::XrosMaterialData::Hand(0)],
            },
        ),
        working(
            "UseOptionFree",
            |g| g.players[0].hand = vec!["T-OPT".into()],
            crate::OpData::UseOptionFree {
                player: 0,
                source: crate::OptionUseSourceData::Hand(0),
                payment: Payment::WithoutPaying,
                used_to_security: false,
                waive_color: false,
            },
        ),
        working(
            "ActivateOptionSideMain",
            |_| {},
            crate::OpData::ActivateOptionSideMain {
                card: "T-DUAL".into(),
            },
        ),
        working(
            "PlaceOptionFromTrashInBattle",
            |g| g.players[0].trash = vec!["T-OPT".into()],
            crate::OpData::PlaceOptionFromTrashInBattle {
                player: 0,
                index: 0,
            },
        ),
        working(
            "PlaceOptionFromHandInBattle",
            |g| g.players[0].hand = vec!["T-OPT".into()],
            crate::OpData::PlaceOptionFromHandInBattle {
                player: 0,
                hand_index: 0,
            },
        ),
        working(
            "PlaceUnderOptionInBattle",
            |g| stacked(g, "T-OPT"),
            crate::OpData::PlaceUnderOptionInBattle {
                card: crate::SelectedUnderCardData::test_selected(2, 0),
            },
        ),
        working(
            "CreateToken",
            |_| {},
            crate::OpData::CreateToken {
                player: 0,
                token: "T-TOKEN".into(),
                count: 1,
            },
        ),
    ]
}

// ── sim/economy.rs, sim/zone_moves.rs, sim/security_ops.rs, sim/security.rs, sim/reveal.rs ──

fn zone_blocked() -> Vec<Blocked> {
    vec![
        blocked(
            "Draw — the deck is empty",
            |g| g.players[0].deck.clear(),
            crate::OpData::Draw { player: 0, n: 1 },
            refused_none(FailReason::Gone),
        ),
        blocked(
            "GainMemory — the opponent's memory-gain lock (ST21-02)",
            memory_lock,
            crate::OpData::GainMemory {
                player: 0,
                delta: 1,
            },
            refused_none(FailReason::PlayerLocked),
        ),
        blocked(
            "GainMemory — the marker already sits at +10 on the gainer's side (§1-4-2)",
            |g| g.memory = 10,
            crate::OpData::GainMemory {
                player: 0,
                delta: 1,
            },
            refused_none(FailReason::NoChange),
        ),
        blocked(
            "GainMemory — the marker already sits at 10 on the opponent's side (§1-4-2)",
            |g| g.memory = -10,
            crate::OpData::GainMemory {
                player: 1,
                delta: 1,
            },
            refused_none(FailReason::NoChange),
        ),
        blocked(
            "SetMemory — the marker already sits there",
            |_| {},
            crate::OpData::SetMemory {
                player: 0,
                value: 5,
            },
            refused_none(FailReason::NoChange),
        ),
        blocked(
            "GainMemoryAtEndOfTurn — invalid player",
            |_| {},
            crate::OpData::GainMemoryAtEndOfTurn {
                player: 2,
                delta: -1,
            },
            refused_none(FailReason::Malformed),
        ),
        blocked(
            "TrashTopDeck — the deck is empty",
            |g| g.players[0].deck.clear(),
            crate::OpData::TrashTopDeck { player: 0, n: 1 },
            refused_none(FailReason::Gone),
        ),
        blocked(
            "MoveToHand — the trash slot is empty",
            |_| {},
            crate::OpData::MoveToHand {
                player: 0,
                zone: CardZone::Trash,
                indices: vec![0],
            },
            refused_none(FailReason::Gone),
        ),
        blocked(
            "TrashFromHand — the hand slot is empty",
            |_| {},
            crate::OpData::TrashFromHand {
                player: 0,
                indices: vec![0],
            },
            refused_none(FailReason::Gone),
        ),
        blocked(
            "ReturnHandToDeckTop — the hand slot is empty",
            |_| {},
            crate::OpData::ReturnHandToDeckTop {
                player: 0,
                index: 0,
            },
            refused_none(FailReason::Gone),
        ),
        blocked(
            "ReturnTrashToDeck — the trash slot is empty",
            |_| {},
            crate::OpData::Simultaneous(crate::SimultaneousData::ReturnTrashToDeck {
                order: PlacementOrder::Choose,
                selections: vec![(0, vec![0])],
                bottom: false,
            }),
            refused_none(FailReason::Gone),
        ),
        blocked(
            "ReturnTrashToDeck — the trash slot is empty",
            |_| {},
            crate::OpData::Simultaneous(crate::SimultaneousData::ReturnTrashToDeck {
                order: PlacementOrder::Choose,
                selections: vec![(0, vec![0])],
                bottom: true,
            }),
            refused_none(FailReason::Gone),
        ),
        blocked(
            "PlaceCardsOnDeckBottom — the named card is not in the hand",
            |_| {},
            crate::OpData::PlaceCardsOnDeckBottom {
                order: PlacementOrder::Choose,
                player: 0,
                cards: vec![(Zone::Hand, 0)],
            },
            refused_none(FailReason::Gone),
        ),
        blocked(
            "BlindReturnOpponentHandToDeckBottom — the hand already holds no more than `keep`",
            |_| {},
            crate::OpData::BlindReturnOpponentHandToDeckBottom {
                chooser: 0,
                keep: 0,
            },
            refused_none(FailReason::NoChange),
        ),
        blocked(
            "ToSecurityFromDeck — the adder's security lock (BT9-103, Q1908)",
            |g| g.no_effect_security_adds_for = Some(0),
            crate::OpData::ToSecurityFromDeck { player: 0, n: 1 },
            refused_none(FailReason::PlayerLocked),
        ),
        blocked(
            "TrashSecurityTop — the security stack is empty",
            |_| {},
            crate::OpData::TrashSecurityTop { player: 0, n: 1 },
            refused_none(FailReason::Gone),
        ),
        blocked(
            "TrashThisSecurityCardAt — the security slot is empty",
            |_| {},
            crate::OpData::TrashThisSecurityCardAt {
                player: 0,
                index: 0,
            },
            refused_none(FailReason::Gone),
        ),
        blocked(
            "PlaceThisSecurityCardUnder — the security slot is empty",
            |_| {},
            crate::OpData::PlaceThisSecurityCardUnder {
                card: SecurityEffectCard {
                    owner: 0,
                    reference: crate::CardRefId {
                        cid: crate::internals::card_instance::Cid(900),
                        generation: 0,
                    },
                },
                host: 2,
            },
            refused_none(FailReason::Gone),
        ),
        blocked(
            "ToSecurityFromTrash — the trash slot is empty",
            |_| {},
            crate::OpData::ToSecurityFromTrash {
                player: 0,
                index: 0,
                top: true,
                face_up: false,
            },
            refused_none(FailReason::Gone),
        ),
        blocked(
            "ShuffleSecurity — the security stack is empty",
            |_| {},
            crate::OpData::ShuffleSecurity { player: 0 },
            refused_none(FailReason::NoChange),
        ),
        blocked(
            "SearchSecurityToHand — the security stack is empty",
            |_| {},
            crate::OpData::SearchSecurityToHand {
                player: 0,
                any_traits: vec![],
                card_type: None,
                prompt: SEARCH.clone(),
            },
            refused_none(FailReason::NothingToPlace),
        ),
        blocked(
            "FlipSecurityFaceUp — the security stack is empty",
            |_| {},
            crate::OpData::FlipSecurityFaceUp { player: 0 },
            refused_none(FailReason::NoChange),
        ),
        blocked(
            "FlipSecurityFaceDown — every security card is already face down",
            |g| g.players[0].security = vec![SecCard::down("T-FILL".into())],
            crate::OpData::FlipSecurityFaceDown { player: 0 },
            refused_none(FailReason::NoChange),
        ),
        blocked(
            "PlaceTopOfThisOnSecurityFacedown — a lone card has nothing beneath to keep (Q1840)",
            |_| {},
            crate::OpData::PlaceTopOfThisOnSecurityFacedown { iid: 2 },
            refused(2, FailReason::NothingToActOn),
        ),
        blocked(
            "TopCardToSecurity — the instance is not on the board",
            |_| {},
            crate::OpData::TopCardToSecurity { iid: 99 },
            refused(99, FailReason::Gone),
        ),
        blocked(
            "PlaceHandCardOnSecurityTopFacedown — the hand slot is empty",
            |_| {},
            crate::OpData::PlaceHandCardOnSecurityTopFacedown {
                player: 0,
                index: 0,
                bottom: false,
                face_up: false,
            },
            refused_none(FailReason::Gone),
        ),
        blocked(
            "RevealAllSecurityChoose — the security stack is empty",
            |_| {},
            crate::OpData::RevealAllSecurityChoose {
                player: 1,
                destination: RevealedSecurityDestination::Trash,
            },
            refused_none(FailReason::Gone),
        ),
        blocked(
            "PlaySecurityCardSelf — the security slot is empty",
            |_| {},
            crate::OpData::PlaySecurityCardSelf {
                player: 0,
                index: 0,
            },
            refused_none(FailReason::Gone),
        ),
        blocked(
            "RevealTopN — the deck is empty",
            revealed_setup(|g| g.players[0].deck.clear(), 0, 1),
            crate::OpData::RouteRevealed {
                batch: RevealBatch::new(0),
                routes: vec![],
                rest: RevealRemainder::DeckBottom,
            },
            refused_none(FailReason::Gone),
        ),
        blocked(
            "RevealTopNToTrash — the deck is empty",
            revealed_setup(|g| g.players[0].deck.clear(), 0, 1),
            crate::OpData::RouteRevealed {
                batch: RevealBatch::new(0),
                routes: vec![],
                rest: RevealRemainder::Trash,
            },
            refused_none(FailReason::Gone),
        ),
        blocked(
            "RevealTopNTrashOffsets — the deck is empty",
            revealed_setup(|g| g.players[0].deck.clear(), 0, 1),
            crate::OpData::RouteRevealed {
                batch: RevealBatch::new(0),
                routes: vec![crate::RevealRouteData::Trash(vec![])],
                rest: RevealRemainder::DeckBottom,
            },
            refused_none(FailReason::Gone),
        ),
        blocked(
            "RevealOpponentTopReturnTopOrBottom — the opponent's deck is empty",
            revealed_setup(|g| g.players[1].deck.clear(), 1, 1),
            crate::OpData::RouteRevealed {
                batch: RevealBatch::new(0),
                routes: vec![],
                rest: RevealRemainder::DeckBottom,
            },
            refused_none(FailReason::Gone),
        ),
        blocked(
            "PlayFromRevealed — the effect-play lock (BT8-097, Q4662)",
            revealed_setup(|g| g.cant_play_digimon_by_effect = Some(0), 0, 1),
            crate::OpData::PlayRevealedCardWithPayment {
                batch: RevealBatch::new(0),
                offset: DeckOffset(0),
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                enters_suspended: false,
            },
            refused_none(FailReason::PlayerLocked),
        ),
        blocked(
            "DigivolveFromRevealed — the revealed card's line does not accept the target",
            revealed_setup(|_| {}, 0, 1),
            crate::OpData::DigivolveRevealed {
                batch: RevealBatch::new(0),
                offset: DeckOffset(0),
                target: 2,
            },
            refused(2, FailReason::NotEligible),
        ),
    ]
}

fn zone_working() -> Vec<Working> {
    vec![
        working("Draw", |_| {}, crate::OpData::Draw { player: 0, n: 1 }),
        working(
            "GainMemory",
            |_| {},
            crate::OpData::GainMemory {
                player: 0,
                delta: 1,
            },
        ),
        working(
            "SetMemory",
            |_| {},
            crate::OpData::SetMemory {
                player: 0,
                value: 3,
            },
        ),
        working(
            "GainMemoryAtEndOfTurn — Q1097: gain suppression does not cancel the loss",
            memory_lock,
            crate::OpData::GainMemoryAtEndOfTurn {
                player: 0,
                delta: -1,
            },
        ),
        working(
            "TrashTopDeck",
            |_| {},
            crate::OpData::TrashTopDeck { player: 0, n: 1 },
        ),
        working(
            "MoveToHand",
            |g| g.players[0].trash = vec!["T-FILL".into()],
            crate::OpData::MoveToHand {
                player: 0,
                zone: CardZone::Trash,
                indices: vec![0],
            },
        ),
        working(
            "TrashFromHand",
            |g| g.players[0].hand = vec!["T-FILL".into()],
            crate::OpData::TrashFromHand {
                player: 0,
                indices: vec![0],
            },
        ),
        working(
            "ReturnHandToDeckTop",
            |g| g.players[0].hand = vec!["T-FILL".into()],
            crate::OpData::ReturnHandToDeckTop {
                player: 0,
                index: 0,
            },
        ),
        working(
            "ReturnTrashToDeck",
            |g| g.players[0].trash = vec!["T-FILL".into()],
            crate::OpData::Simultaneous(crate::SimultaneousData::ReturnTrashToDeck {
                order: PlacementOrder::Choose,
                selections: vec![(0, vec![0])],
                bottom: false,
            }),
        ),
        working(
            "ReturnTrashToDeck",
            |g| g.players[0].trash = vec!["T-EGG".into()],
            crate::OpData::Simultaneous(crate::SimultaneousData::ReturnTrashToDeck {
                order: PlacementOrder::Choose,
                selections: vec![(0, vec![0])],
                bottom: true,
            }),
        ),
        working(
            "PlaceCardsOnDeckBottom",
            |g| g.players[0].hand = vec!["T-FILL".into()],
            crate::OpData::PlaceCardsOnDeckBottom {
                order: PlacementOrder::Choose,
                player: 0,
                cards: vec![(Zone::Hand, 0)],
            },
        ),
        working(
            "BlindReturnOpponentHandToDeckBottom",
            |g| g.players[1].hand = vec!["T-FILL".into()],
            crate::OpData::BlindReturnOpponentHandToDeckBottom {
                chooser: 0,
                keep: 0,
            },
        ),
        working(
            "ToSecurityFromDeck",
            |_| {},
            crate::OpData::ToSecurityFromDeck { player: 0, n: 1 },
        ),
        working(
            "TrashSecurityTop",
            |g| g.players[0].security = vec![SecCard::down("T-FILL".into())],
            crate::OpData::TrashSecurityTop { player: 0, n: 1 },
        ),
        working(
            "TrashThisSecurityCardAt",
            |g| g.players[0].security = vec![SecCard::down("T-FILL".into())],
            crate::OpData::TrashThisSecurityCardAt {
                player: 0,
                index: 0,
            },
        ),
        working(
            "PlaceThisSecurityCardUnder",
            |g| {
                let mut slot = SecCard::down("T-FILL".into());
                slot.card.identity.cid = crate::internals::card_instance::Cid(900);
                g.players[0].security = vec![slot];
            },
            crate::OpData::PlaceThisSecurityCardUnder {
                card: SecurityEffectCard {
                    owner: 0,
                    reference: crate::CardRefId {
                        cid: crate::internals::card_instance::Cid(900),
                        generation: 0,
                    },
                },
                host: 2,
            },
        ),
        working(
            "ToSecurityFromTrash",
            |g| g.players[0].trash = vec!["T-FILL".into()],
            crate::OpData::ToSecurityFromTrash {
                player: 0,
                index: 0,
                top: true,
                face_up: false,
            },
        ),
        working(
            "ShuffleSecurity",
            |g| {
                g.players[0].security = vec![
                    SecCard::down("T-FILL".into()),
                    SecCard::down("T-LV4".into()),
                ]
            },
            crate::OpData::ShuffleSecurity { player: 0 },
        ),
        // Two candidates; the mandatory inspection takes an optional subset of one.
        Working {
            name: "SearchSecurityToHand",
            setup: Box::new(|g| {
                g.players[0].security = vec![
                    SecCard::down("T-FILL".into()),
                    SecCard::down("T-LV4".into()),
                ]
            }),
            op: crate::OpData::SearchSecurityToHand {
                player: 0,
                any_traits: vec![],
                card_type: None,
                prompt: SEARCH.clone(),
            },
            controller: 0,
            answers: vec![Answer::Indices(vec![0])],
        },
        working(
            "FlipSecurityFaceUp",
            |g| g.players[0].security = vec![SecCard::down("T-FILL".into())],
            crate::OpData::FlipSecurityFaceUp { player: 0 },
        ),
        working(
            "FlipSecurityFaceDown",
            |g| g.players[0].security = vec![SecCard::up("T-FILL".into())],
            crate::OpData::FlipSecurityFaceDown { player: 0 },
        ),
        working(
            "PlaceTopOfThisOnSecurityFacedown",
            |g| stacked(g, "T-LV4"),
            crate::OpData::PlaceTopOfThisOnSecurityFacedown { iid: 2 },
        ),
        working(
            "TopCardToSecurity",
            |g| stacked(g, "T-LV4"),
            crate::OpData::TopCardToSecurity { iid: 2 },
        ),
        working(
            "PlaceHandCardOnSecurityTopFacedown",
            |g| g.players[0].hand = vec!["T-FILL".into()],
            crate::OpData::PlaceHandCardOnSecurityTopFacedown {
                player: 0,
                index: 0,
                bottom: false,
                face_up: false,
            },
        ),
        // Two cards, so the activating player picks one and the "restore + shuffle" still has
        // a stack.
        Working {
            name: "RevealAllSecurityChoose",
            setup: Box::new(|g| {
                g.players[1].security = vec![
                    SecCard::down("T-FILL".into()),
                    SecCard::down("T-LV4".into()),
                ]
            }),
            op: crate::OpData::RevealAllSecurityChoose {
                player: 1,
                destination: RevealedSecurityDestination::Trash,
            },
            controller: 0,
            answers: vec![Answer::Number(0)],
        },
        working(
            "PlaySecurityCardSelf",
            |g| g.players[0].security = vec![SecCard::down("T-FILL".into())],
            crate::OpData::PlaySecurityCardSelf {
                player: 0,
                index: 0,
            },
        ),
        working(
            "RevealTopN",
            revealed_setup(|_| {}, 0, 1),
            crate::OpData::RouteRevealed {
                batch: RevealBatch::new(0),
                routes: vec![],
                rest: RevealRemainder::DeckBottom,
            },
        ),
        working(
            "RevealTopNToTrash",
            revealed_setup(|_| {}, 0, 1),
            crate::OpData::RouteRevealed {
                batch: RevealBatch::new(0),
                routes: vec![],
                rest: RevealRemainder::Trash,
            },
        ),
        working(
            "RevealTopNTrashOffsets",
            revealed_setup(|_| {}, 0, 1),
            crate::OpData::RouteRevealed {
                batch: RevealBatch::new(0),
                routes: vec![crate::RevealRouteData::Trash(vec![])],
                rest: RevealRemainder::DeckBottom,
            },
        ),
        working(
            "RevealOpponentTopReturnTopOrBottom",
            revealed_setup(|_| {}, 1, 1),
            crate::OpData::RouteRevealed {
                batch: RevealBatch::new(0),
                routes: vec![],
                rest: RevealRemainder::DeckBottom,
            },
        ),
        working(
            "PlayFromRevealed",
            revealed_setup(|_| {}, 0, 1),
            crate::OpData::PlayRevealedCardWithPayment {
                batch: RevealBatch::new(0),
                offset: DeckOffset(0),
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                enters_suspended: false,
            },
        ),
        working(
            "DigivolveFromRevealed",
            revealed_setup(|g| g.players[0].deck.push("T-LV4".into()), 0, 1),
            crate::OpData::DigivolveRevealed {
                batch: RevealBatch::new(0),
                offset: DeckOffset(0),
                target: 2,
            },
        ),
    ]
}

// ── sim/buffs.rs, sim/effect_box.rs, sim/attack.rs, sim/turn.rs ──

fn buff_blocked() -> Vec<Blocked> {
    let d = crate::DurationData::ThisTurn;
    vec![
        blocked(
            "ModifyDp — a Tamer has no DP to modify (§2-5-3)",
            |g| tamer_with(g, &[]),
            crate::OpData::ModifyDp {
                iid: 3,
                delta: -1000,
                duration: d,
            },
            refused(3, FailReason::NotEligible),
        ),
        blocked(
            "Unsuspend — it is already unsuspended (§1-3-3)",
            |_| {},
            crate::OpData::Unsuspend { iid: 2 },
            refused(2, FailReason::NoChange),
        ),
        // Q1598: the owner may decline the "trash 1 card to unsuspend" tax, and then it stays
        // suspended. The player chose that, so nothing refused it.
        Blocked {
            name: "Unsuspend — the owner declined the unsuspend tax (Q1598)",
            setup: Box::new(|g| {
                stacked(g, "T-UTAX");
                suspended(g);
                g.players[0].hand = vec!["T-FILL".into()];
            }),
            op: crate::OpData::Unsuspend { iid: 2 },
            controller: 0,
            answers: vec![Answer::Bool(false)],
            refusal: None,
        },
        blocked(
            "SkipNextUnsuspend — the instance is not on the board",
            |_| {},
            crate::OpData::SkipNextUnsuspend { iid: 99 },
            refused(99, FailReason::Gone),
        ),
        blocked(
            "SkipNextUnsuspendIfDpAtMost — the instance is not on the board",
            |_| {},
            crate::OpData::SkipNextUnsuspendIfDpAtMost {
                iid: 99,
                max_dp: 3000,
            },
            refused(99, FailReason::Gone),
        ),
        blocked(
            "GrantEffect — the recipient is not on the board",
            |_| {},
            crate::OpData::GrantEffect {
                targets: vec![99],
                source: "T-GRANTER".into(),
                effect_idx: 0,
                expires: d,
            },
            refused(99, FailReason::Gone),
        ),
        blocked(
            "ModifyPlayCost — the instance is not on the board",
            |_| {},
            crate::OpData::ModifyPlayCost {
                iid: 99,
                delta: -1,
                duration: d,
            },
            refused(99, FailReason::Gone),
        ),
        blocked(
            "GrantKeyword — the recipient is not on the board",
            |_| {},
            crate::OpData::GrantKeyword {
                targets: vec![99],
                keyword: Kw::Blocker,
                duration: d,
            },
            refused(99, FailReason::Gone),
        ),
        blocked(
            "AddColor — the recipient is not on the board",
            |_| {},
            crate::OpData::AddColor {
                targets: vec![99],
                colors: vec![Color::Blue],
                duration: d,
            },
            refused(99, FailReason::Gone),
        ),
        blocked(
            "Restrict — the instance is not on the board",
            |_| {},
            crate::OpData::Restrict {
                iid: 99,
                restriction: Restriction::Attack,
                duration: d,
            },
            refused(99, FailReason::Gone),
        ),
        blocked(
            "AllowAttackUnsuspended — the instance is not on the board",
            |_| {},
            crate::OpData::AllowAttackUnsuspended {
                iid: 99,
                scope: AttackUnsuspendedScope::Any,
                duration: d,
            },
            refused(99, FailReason::Gone),
        ),
        blocked(
            "GrantImmunity — the recipient is not on the board",
            |_| {},
            crate::OpData::GrantImmunity {
                targets: vec![99],
                immunity: Immunity::DeletionByEffects,
                duration: d,
            },
            refused(99, FailReason::Gone),
        ),
        blocked(
            "GrantImmunityDuring — the recipient is not on the board",
            |_| {},
            crate::OpData::GrantImmunityDuring {
                targets: vec![99],
                immunity: Immunity::DeletionByEffects,
                turn: TurnScope::OpponentTurn,
                duration: d,
            },
            refused(99, FailReason::Gone),
        ),
        blocked(
            "GrantSuppressCheckedOptionSecurity — the recipient is not on the board",
            |_| {},
            crate::OpData::GrantSuppressCheckedOptionSecurity {
                targets: vec![99],
                duration: d,
            },
            refused(99, FailReason::Gone),
        ),
        blocked(
            "SetBaseDp — a Tamer has no DP to override (§2-5-3)",
            |g| tamer_with(g, &[]),
            crate::OpData::SetBaseDp {
                iid: 3,
                value: 1000,
                duration: d,
            },
            refused(3, FailReason::NotEligible),
        ),
        blocked(
            "TreatTamerAsDigimon — the target is a Digimon, not a Tamer",
            |_| {},
            crate::OpData::TreatTamerAsDigimon {
                iid: 2,
                dp: 3000,
                duration: d,
            },
            refused(2, FailReason::NotEligible),
        ),
        blocked(
            "OverrideCardInfo — the target is not on the board",
            |_| {},
            crate::OpData::OverrideCardInfo {
                targets: vec![99],
                name: Some(crate::NameOverride::test_name("Othermon")),
                colors: vec![],
                base_dp: None,
                duration: d,
            },
            refused(99, FailReason::Gone),
        ),
        blocked(
            "GrantXrosWildcard — the instance is not on the board",
            |_| {},
            crate::OpData::GrantXrosWildcard { iid: 99 },
            refused(99, FailReason::Gone),
        ),
        blocked(
            "GrantAllianceExtra — the recipient is not on the board",
            |_| {},
            crate::OpData::GrantAllianceExtra {
                targets: vec![99],
                count: 1,
                duration: d,
            },
            refused(99, FailReason::Gone),
        ),
        blocked(
            "ActivateEffectBox — the target prints no box of that timing",
            |_| {},
            crate::OpData::ActivateEffectBox {
                invocation: crate::EffectInvocationData::default(),
                target_iid: 2,
                when: When::OnPlay,
                include_under: false,
                only_bottom: false,
                only_top_under: false,
            },
            refused(2, FailReason::NotEligible),
        ),
        blocked(
            "ActivateSecurityEffectBox — the security card is face down (§15-14-5)",
            |g| g.players[0].security = vec![SecCard::down("T-GRANTER".into())],
            crate::OpData::ActivateSecurityEffectBox {
                invocation: crate::EffectInvocationData::default(),
                player: 0,
                sec_index: 0,
                when: When::Main,
            },
            refused_none(FailReason::NotEligible),
        ),
        blocked(
            "EndTheAttack — nothing is attacking",
            |_| {},
            crate::OpData::EndTheAttack,
            refused_none(FailReason::NoContext),
        ),
        blocked(
            "ForceAttack — the attacker is not on the board",
            |_| {},
            crate::OpData::ForceAttack {
                attacker: 99,
                end_of_turn: false,
                suspend: true,
                digimon_only: false,
            },
            refused(99, FailReason::Gone),
        ),
        blocked(
            "EndOfTurnAttack — a new attack can't be declared during an attack (Q6408)",
            in_flight_attack,
            crate::OpData::EndOfTurnAttack {
                attacker: 2,
                suspend: true,
            },
            refused(2, FailReason::Prohibited),
        ),
        blocked(
            "OptionalDigimonAttack — the attacker is suspended (§11-2-5)",
            suspended,
            crate::OpData::OptionalDigimonAttack {
                attacker: 2,
                scope: OptionalAttackScope::Player,
                end_of_turn: false,
            },
            refused(2, FailReason::NotEligible),
        ),
        // The other way an optional attack does nothing: a legal target was offered and the
        // player said no. Nothing refused it — the "may" is the player's, and a refusal here
        // would tell a reader the engine stopped something.
        Blocked {
            name: "OptionalDigimonAttack — a legal Digimon target the player declined",
            setup: Box::new(opponent_suspended),
            op: crate::OpData::OptionalDigimonAttack {
                attacker: 2,
                scope: OptionalAttackScope::Digimon,
                end_of_turn: false,
            },
            controller: 0,
            answers: vec![Answer::Iids(vec![])],
            refusal: None,
        },
        Blocked {
            name: "OptionalDigimonAttack — the Any scope, declined at the target menu",
            setup: Box::new(opponent_suspended),
            op: crate::OpData::OptionalDigimonAttack {
                attacker: 2,
                scope: OptionalAttackScope::Any,
                end_of_turn: false,
            },
            controller: 0,
            answers: vec![Answer::Number(0)], // slot 0 is the decline
            refusal: None,
        },
        blocked(
            "BattleByEffect — a Digimon can't battle itself",
            |_| {},
            crate::OpData::BattleByEffect {
                attacker: 2,
                target: 2,
                comparison: BattleComparison::Rules,
            },
            refused(2, FailReason::NotEligible),
        ),
        blocked(
            "HatchDigiEgg — the Digi-Egg deck is empty",
            |_| {},
            crate::OpData::HatchDigiEgg { player: 0 },
            refused_none(FailReason::Gone),
        ),
        blocked(
            "MoveBreedingToBattle — nothing in the breeding area may move (§6-4)",
            |_| {},
            crate::OpData::MoveBreedingToBattle { player: 0 },
            refused_none(FailReason::NotEligible),
        ),
        {
            let mut case = blocked(
                "WinGame — terminal processing does not run another handler or refusal",
                |g| g.result = Some(crate::GameResult::Win { player: 1 }),
                crate::OpData::WinGame { player: 0 },
                refused_none(FailReason::NoChange),
            );
            // §1-2-2: no later processing occurs after the first declared verdict.
            case.refusal = None;
            case
        },
        blocked(
            "PlayHandCardToBreeding — the hand slot is empty",
            |_| {},
            crate::OpData::PlayHandCardToBreeding {
                player: 0,
                hand_index: 0,
                payment: Payment::WithoutPaying,
            },
            refused_none(FailReason::Gone),
        ),
        blocked(
            "PlayTrashCardToBreeding — the trash slot is empty",
            |_| {},
            crate::OpData::PlayTrashCardToBreeding {
                player: 0,
                trash_index: 0,
                payment: Payment::WithoutPaying,
            },
            refused_none(FailReason::Gone),
        ),
    ]
}

fn buff_working() -> Vec<Working> {
    let d = crate::DurationData::ThisTurn;
    vec![
        working(
            "ModifyDp",
            |_| {},
            crate::OpData::ModifyDp {
                iid: 2,
                delta: -1000,
                duration: d,
            },
        ),
        working("Unsuspend", suspended, crate::OpData::Unsuspend { iid: 2 }),
        working(
            "SkipNextUnsuspend",
            |_| {},
            crate::OpData::SkipNextUnsuspend { iid: 2 },
        ),
        working(
            "SkipNextUnsuspendIfDpAtMost",
            |_| {},
            crate::OpData::SkipNextUnsuspendIfDpAtMost {
                iid: 2,
                max_dp: 3000,
            },
        ),
        working(
            "GrantEffect",
            |_| {},
            crate::OpData::GrantEffect {
                targets: vec![2],
                source: "T-GRANTER".into(),
                effect_idx: 0,
                expires: d,
            },
        ),
        working(
            "ModifyPlayCost",
            |_| {},
            crate::OpData::ModifyPlayCost {
                iid: 2,
                delta: -1,
                duration: d,
            },
        ),
        working(
            "GrantKeyword",
            |_| {},
            crate::OpData::GrantKeyword {
                targets: vec![2],
                keyword: Kw::Blocker,
                duration: d,
            },
        ),
        working(
            "AddColor",
            |_| {},
            crate::OpData::AddColor {
                targets: vec![2],
                colors: vec![Color::Blue],
                duration: d,
            },
        ),
        working(
            "Restrict",
            |_| {},
            crate::OpData::Restrict {
                iid: 2,
                restriction: Restriction::Attack,
                duration: d,
            },
        ),
        working(
            "AllowAttackUnsuspended",
            |_| {},
            crate::OpData::AllowAttackUnsuspended {
                iid: 2,
                scope: AttackUnsuspendedScope::Any,
                duration: d,
            },
        ),
        working(
            "GrantImmunity",
            |_| {},
            crate::OpData::GrantImmunity {
                targets: vec![2],
                immunity: Immunity::DeletionByEffects,
                duration: d,
            },
        ),
        working(
            "GrantImmunityDuring",
            |_| {},
            crate::OpData::GrantImmunityDuring {
                targets: vec![2],
                immunity: Immunity::DeletionByEffects,
                turn: TurnScope::OpponentTurn,
                duration: d,
            },
        ),
        working(
            "GrantSuppressCheckedOptionSecurity",
            |_| {},
            crate::OpData::GrantSuppressCheckedOptionSecurity {
                targets: vec![2],
                duration: d,
            },
        ),
        working(
            "SetBaseDp",
            |_| {},
            crate::OpData::SetBaseDp {
                iid: 2,
                value: 9000,
                duration: d,
            },
        ),
        working(
            "TreatTamerAsDigimon",
            |g| tamer_with(g, &[]),
            crate::OpData::TreatTamerAsDigimon {
                iid: 3,
                dp: 3000,
                duration: d,
            },
        ),
        working(
            "OverrideCardInfo",
            |_| {},
            crate::OpData::OverrideCardInfo {
                targets: vec![2],
                name: Some(crate::NameOverride::test_name("Othermon")),
                colors: vec![],
                base_dp: None,
                duration: d,
            },
        ),
        working(
            "GrantXrosWildcard",
            |_| {},
            crate::OpData::GrantXrosWildcard { iid: 2 },
        ),
        working(
            "GrantAllianceExtra",
            |_| {},
            crate::OpData::GrantAllianceExtra {
                targets: vec![2],
                count: 1,
                duration: d,
            },
        ),
        working(
            "ActivateEffectBox",
            |g| g.players[0].battle.push(inst(4, &["T-GRANTER"])),
            crate::OpData::ActivateEffectBox {
                invocation: crate::EffectInvocationData::default(),
                target_iid: 4,
                when: When::Main,
                include_under: false,
                only_bottom: false,
                only_top_under: false,
            },
        ),
        working(
            "ActivateSecurityEffectBox",
            |g| g.players[0].security = vec![SecCard::up("T-GRANTER".into())],
            crate::OpData::ActivateSecurityEffectBox {
                invocation: crate::EffectInvocationData::default(),
                player: 0,
                sec_index: 0,
                when: When::Main,
            },
        ),
        working(
            "EndTheAttack",
            in_flight_attack,
            crate::OpData::EndTheAttack,
        ),
        working(
            "ForceAttack",
            |g| g.players[1].security = vec![SecCard::down("T-FILL".into())],
            crate::OpData::ForceAttack {
                attacker: 2,
                end_of_turn: false,
                suspend: true,
                digimon_only: false,
            },
        ),
        // The offer carries a decline slot, so the one legal target is answered as option 1.
        Working {
            name: "EndOfTurnAttack",
            setup: Box::new(|g| g.players[1].security = vec![SecCard::down("T-FILL".into())]),
            op: crate::OpData::EndOfTurnAttack {
                attacker: 2,
                suspend: true,
            },
            controller: 0,
            answers: vec![Answer::Number(1)],
        },
        working(
            "OptionalDigimonAttack",
            |g| g.players[1].security = vec![SecCard::down("T-FILL".into())],
            crate::OpData::OptionalDigimonAttack {
                attacker: 2,
                scope: OptionalAttackScope::Player,
                end_of_turn: false,
            },
        ),
        working(
            "BattleByEffect",
            |_| {},
            crate::OpData::BattleByEffect {
                attacker: 2,
                target: 10,
                comparison: BattleComparison::Rules,
            },
        ),
        working(
            "HatchDigiEgg",
            |g| g.players[0].egg_deck = vec!["T-EGG".into()],
            crate::OpData::HatchDigiEgg { player: 0 },
        ),
        working(
            "MoveBreedingToBattle",
            |g| g.players[0].breeding.push(inst(20, &["T-FILL"])),
            crate::OpData::MoveBreedingToBattle { player: 0 },
        ),
        working("WinGame", |_| {}, crate::OpData::WinGame { player: 0 }),
        working(
            "PlayHandCardToBreeding",
            |g| g.players[0].hand = vec!["T-FILL".into()],
            crate::OpData::PlayHandCardToBreeding {
                player: 0,
                hand_index: 0,
                payment: Payment::WithoutPaying,
            },
        ),
        working(
            "PlayTrashCardToBreeding",
            |g| g.players[0].trash = vec!["T-FILL".into()],
            crate::OpData::PlayTrashCardToBreeding {
                player: 0,
                trash_index: 0,
                payment: Payment::WithoutPaying,
            },
        ),
    ]
}

// ───────────────────────────── the count and identity tables ─────────────────────────────

/// What a count op owes on the board its case sets up.
pub(super) enum Landing {
    /// The op asked for an exact amount and fewer landed: it reports the number that did, and
    /// that it did not do what it says.
    Short,
    /// What landed IS the op doing what it says — an "as many as possible" op, or an exact
    /// amount that was met.
    Whole,
}

/// One board on which a count op lands a KNOWN number of things — fewer than it asked for, or
/// all it could ask for — and the count it must report.
pub(super) struct Partial {
    pub name: &'static str,
    pub setup: Setup,
    pub op: Op,
    pub answers: Vec<Answer>,
    pub count: usize,
    pub landing: Landing,
}

fn partial(
    name: &'static str,
    setup: impl Fn(&mut Game) + 'static,
    op: Op,
    count: usize,
    landing: Landing,
) -> Partial {
    Partial {
        name,
        setup: Box::new(setup),
        op: op.clone(),
        answers: if matches!(
            &op,
            crate::OpData::RouteRevealed {
                rest: RevealRemainder::DeckBottom | RevealRemainder::DeckTop,
                ..
            } | crate::OpData::BlindReturnOpponentHandToDeckBottom { .. }
                | crate::OpData::ToSecurityFromDeck { .. }
        ) && count > 1
        {
            vec![Answer::Indices((0..count).collect())]
        } else {
            vec![]
        },
        count,
        landing,
    }
}

/// p1's Lv.4 (iid 10) gets a Lv.3 digivolution card, so a peel can take exactly one.
fn opponent_stacked(g: &mut Game) {
    for i in g.players[1].battle.iter_mut() {
        if i.iid == 10 {
            i.stack_mut().insert(0, "T-FILL".into());
        }
    }
}

/// Every counted op, on a board where the number it reports is known in advance. `board()` holds
/// six deck cards per player, so "seven" is always one more than the deck can give.
pub(super) fn partial_cases() -> Vec<Partial> {
    let d = crate::DurationData::ThisTurn;
    vec![
        partial(
            "Draw — the deck runs out",
            |_| {},
            crate::OpData::Draw { player: 0, n: 7 },
            6,
            Landing::Short,
        ),
        // §1-4-2-2: at 8 a "+3" reaches the bound after two steps.
        partial(
            "GainMemory — the marker reaches the +10 bound part-way (§1-4-2-2)",
            |g| g.memory = 8,
            crate::OpData::GainMemory {
                player: 0,
                delta: 3,
            },
            2,
            Landing::Short,
        ),
        partial(
            "GainMemory — a loss on the opponent's side moves the marker every step",
            |g| g.memory = 0,
            crate::OpData::GainMemory {
                player: 1,
                delta: 3,
            },
            3,
            Landing::Whole,
        ),
        partial(
            "TrashTopDeck — the deck runs out",
            |_| {},
            crate::OpData::TrashTopDeck { player: 0, n: 7 },
            6,
            Landing::Short,
        ),
        partial(
            "MoveToHand — one of two slots is past the end of the trash",
            |g| g.players[0].trash = vec!["T-FILL".into()],
            crate::OpData::MoveToHand {
                player: 0,
                zone: CardZone::Trash,
                indices: vec![0, 5],
            },
            1,
            Landing::Short,
        ),
        partial(
            "TrashFromHand — one of two slots is past the end of the hand",
            |g| g.players[0].hand = vec!["T-FILL".into()],
            crate::OpData::TrashFromHand {
                player: 0,
                indices: vec![0, 3],
            },
            1,
            Landing::Short,
        ),
        partial(
            "ReturnTrashToDeck — one of two slots is past the end of the trash",
            |g| g.players[0].trash = vec!["T-FILL".into()],
            crate::OpData::Simultaneous(crate::SimultaneousData::ReturnTrashToDeck {
                order: PlacementOrder::Choose,
                selections: vec![(0, vec![0, 3])],
                bottom: false,
            }),
            1,
            Landing::Short,
        ),
        partial(
            "ReturnTrashToDeck — one of two slots is past the end of the trash",
            |g| g.players[0].trash = vec!["T-EGG".into()],
            crate::OpData::Simultaneous(crate::SimultaneousData::ReturnTrashToDeck {
                order: PlacementOrder::Choose,
                selections: vec![(0, vec![0, 3])],
                bottom: true,
            }),
            1,
            Landing::Short,
        ),
        partial(
            "PlaceCardsOnDeckBottom — one of two named cards is not in the hand",
            |g| g.players[0].hand = vec!["T-FILL".into()],
            crate::OpData::PlaceCardsOnDeckBottom {
                order: PlacementOrder::Choose,
                player: 0,
                cards: vec![(Zone::Hand, 0), (Zone::Hand, 1)],
            },
            1,
            Landing::Short,
        ),
        partial(
            "BlindReturnOpponentHandToDeckBottom — down to `keep` is the whole op",
            |g| g.players[1].hand = vec!["T-FILL".into(); 3],
            crate::OpData::BlindReturnOpponentHandToDeckBottom {
                chooser: 0,
                keep: 1,
            },
            2,
            Landing::Whole,
        ),
        partial(
            "ToSecurityFromDeck — the deck runs out",
            |_| {},
            crate::OpData::ToSecurityFromDeck { player: 0, n: 7 },
            6,
            Landing::Short,
        ),
        partial(
            "TrashSecurityTop — the security stack runs out",
            |g| g.players[0].security = vec![SecCard::down("T-FILL".into())],
            crate::OpData::TrashSecurityTop { player: 0, n: 2 },
            1,
            Landing::Short,
        ),
        partial(
            "RevealTopN — the deck runs out",
            revealed_setup(|_| {}, 0, 7),
            crate::OpData::RouteRevealed {
                batch: RevealBatch::new(0),
                routes: vec![],
                rest: RevealRemainder::DeckBottom,
            },
            6,
            Landing::Short,
        ),
        partial(
            "RevealTopNToTrash — the deck runs out",
            revealed_setup(|_| {}, 0, 7),
            crate::OpData::RouteRevealed {
                batch: RevealBatch::new(0),
                routes: vec![],
                rest: RevealRemainder::Trash,
            },
            6,
            Landing::Short,
        ),
        partial(
            "RevealTopNTrashOffsets — the deck runs out",
            revealed_setup(|_| {}, 0, 7),
            crate::OpData::RouteRevealed {
                batch: RevealBatch::new(0),
                routes: vec![crate::RevealRouteData::Trash(vec![])],
                rest: RevealRemainder::DeckBottom,
            },
            6,
            Landing::Short,
        ),
        partial(
            "RevealOpponentTopReturnTopOrBottom — the opponent's deck runs out",
            revealed_setup(|_| {}, 1, 7),
            crate::OpData::RouteRevealed {
                batch: RevealBatch::new(0),
                routes: vec![],
                rest: RevealRemainder::DeckBottom,
            },
            6,
            Landing::Short,
        ),
        // Two chosen offsets; the DP-threshold lock (BT14-017) bars the 3000-DP card at offset 0,
        // the 4000-DP card at offset 1 is played (Q4662: a barred card is revealed, not played).
        partial(
            "PlayFromRevealed — one of two chosen cards is barred by the play lock",
            revealed_setup(
                |g| {
                    g.players[0].deck = vec!["T-PLAIN".into(), "T-FILL".into()];
                    g.cant_play_digimon_under_dp_by_effect = Some((0, 3000));
                },
                0,
                2,
            ),
            crate::OpData::Simultaneous(crate::SimultaneousData::PlayWithoutPaying {
                sources: vec![DeckOffset(0), DeckOffset(1)]
                    .into_iter()
                    .map(|offset| crate::PlaySourceData::Revealed {
                        batch: RevealBatch::new(0),
                        offset,
                    })
                    .collect(),
                trigger_on_play: true,
                enters_suspended: false,
                then_grant: None,
            }),
            1,
            Landing::Short,
        ),
        partial(
            "PlaceTrashCardsUnder — one of two slots is past the end of the trash",
            |g| g.players[0].trash = vec!["T-FILL".into()],
            crate::OpData::PlaceTrashCardsUnder {
                order: PlacementOrder::Choose,
                player: 0,
                host: 2,
                indices: vec![0, 3],
                below_top: false,
            },
            1,
            Landing::Short,
        ),
        partial(
            "PlaceUnderTamerFromHand — one of two slots is past the end of the hand",
            |g| {
                tamer_with(g, &[]);
                g.players[0].hand = vec!["T-FILL".into()];
            },
            crate::OpData::PlaceUnderTamerFromHand {
                tamer: 3,
                hand_indices: vec![0, 3],
            },
            1,
            Landing::Short,
        ),
        partial(
            "SaveDigivolutionCardsUnderTamer — one of two positions is not a digivolution card",
            |g| {
                tamer_with(g, &[]);
                stacked(g, "T-LV4");
            },
            crate::OpData::SaveDigivolutionCardsUnderTamer {
                order: PlacementOrder::Choose,
                from: 2,
                tamer: 3,
                cards: crate::UnderCardSetData::Chosen(
                    vec![0, 5]
                        .into_iter()
                        .map(|position| crate::SelectedUnderCardData::test_selected(2, position))
                        .collect(),
                ),
            },
            1,
            Landing::Short,
        ),
        partial(
            "StagePlayUnderTamerCards — one of two sources is not stored under the Tamer",
            |g| tamer_with(g, &["T-FILL"]),
            crate::OpData::StagePlayUnderTamerCards {
                order: PlacementOrder::Choose,
                player: 0,
                sources: vec![(3, 0), (3, 4)]
                    .into_iter()
                    .map(|(host, position)| {
                        crate::SelectedUnderCardData::test_selected(host, position)
                    })
                    .collect(),
            },
            1,
            Landing::Short,
        ),
        partial(
            "StagePlayTrashCardsUnder — one of two slots is past the end of the trash",
            |g| g.players[0].trash = vec!["T-FILL".into()],
            crate::OpData::StagePlayTrashCardsUnder {
                player: 0,
                indices: vec![0, 3],
            },
            1,
            Landing::Short,
        ),
        partial(
            "StagePlaySecurityCardsUnder — one of two slots is past the end of the stack",
            |g| g.players[0].security = vec![SecCard::down("T-FILL".into())],
            crate::OpData::StagePlaySecurityCardsUnder {
                order: PlacementOrder::Choose,
                player: 0,
                indices: vec![0, 3],
            },
            1,
            Landing::Short,
        ),
        // Q4859: "3, or as many as possible" with one card of that name under the host.
        partial(
            "PlayUpToNNamedFromDigivolution — only one card of that name exists (Q4859)",
            |g| stacked(g, "T-FILL"),
            crate::OpData::PlayUpToNNamedFromDigivolution {
                host: 2,
                name: "Fillmon".into(),
                count: 3,
                optional: false,
                pick: NAMED_PICK.clone(),
            },
            1,
            Landing::Whole,
        ),
        // Q4860: three of that name exist, so "3, or as many as possible" needs all three.
        partial(
            "PlayUpToNNamedFromDigivolution — every card of that name is played (Q4860)",
            |g| {
                stacked(g, "T-FILL");
                stacked(g, "T-FILL");
                stacked(g, "T-FILLB");
            },
            crate::OpData::PlayUpToNNamedFromDigivolution {
                host: 2,
                name: "Fillmon".into(),
                count: 3,
                optional: false,
                pick: NAMED_PICK.clone(),
            },
            3,
            Landing::Whole,
        ),
        // Q4861: two of that name exist and the DP-threshold lock (BT14-017) bars the 3000-DP one —
        // an attempted play that did not happen, so the op fell short of the two it owed.
        partial(
            "PlayUpToNNamedFromDigivolution — a play prohibition keeps one of two under (Q4861)",
            |g| {
                stacked(g, "T-FILL");
                stacked(g, "T-FILLB");
                g.cant_play_digimon_under_dp_by_effect = Some((0, 3000));
            },
            crate::OpData::PlayUpToNNamedFromDigivolution {
                host: 2,
                name: "Fillmon".into(),
                count: 3,
                optional: false,
                pick: NAMED_PICK.clone(),
            },
            1,
            Landing::Short,
        ),
        // §15-7-3: an exact amount the host cannot supply is not performed in part — nothing goes.
        partial(
            "TrashLinks — Exact(2) with one link card present trashes nothing (§15-7-3)",
            |g| linked(g, &["T-LINK"]),
            crate::OpData::TrashLinks {
                iid: 2,
                amount: LinkTrashAmount::Exact(2),
                picked: false,
            },
            0,
            Landing::Short,
        ),
        partial(
            "TrashLinks — All empties the pile, however many it holds",
            |g| linked(g, &["T-LINK", "T-LINK"]),
            crate::OpData::TrashLinks {
                iid: 2,
                amount: LinkTrashAmount::All,
                picked: false,
            },
            2,
            Landing::Whole,
        ),
        partial(
            "GrantEffect — one of two recipients is not on the board",
            |_| {},
            crate::OpData::GrantEffect {
                targets: vec![2, 99],
                source: "T-GRANTER".into(),
                effect_idx: 0,
                expires: d,
            },
            1,
            Landing::Short,
        ),
        partial(
            "GrantKeyword — one of two recipients is not on the board",
            |_| {},
            crate::OpData::GrantKeyword {
                targets: vec![2, 99],
                keyword: Kw::Blocker,
                duration: d,
            },
            1,
            Landing::Short,
        ),
        partial(
            "AddColor — one of two recipients is not on the board",
            |_| {},
            crate::OpData::AddColor {
                targets: vec![2, 99],
                colors: vec![Color::Blue],
                duration: d,
            },
            1,
            Landing::Short,
        ),
        partial(
            "GrantImmunity — one of two recipients is not on the board",
            |_| {},
            crate::OpData::GrantImmunity {
                targets: vec![2, 99],
                immunity: Immunity::DeletionByEffects,
                duration: d,
            },
            1,
            Landing::Short,
        ),
        partial(
            "GrantImmunityDuring — one of two recipients is not on the board",
            |_| {},
            crate::OpData::GrantImmunityDuring {
                targets: vec![2, 99],
                immunity: Immunity::DeletionByEffects,
                turn: TurnScope::OpponentTurn,
                duration: d,
            },
            1,
            Landing::Short,
        ),
        partial(
            "GrantSuppressCheckedOptionSecurity — one of two recipients is not on the board",
            |_| {},
            crate::OpData::GrantSuppressCheckedOptionSecurity {
                targets: vec![2, 99],
                duration: d,
            },
            1,
            Landing::Short,
        ),
        partial(
            "OverrideCardInfo — one of two targets is not on the board",
            |_| {},
            crate::OpData::OverrideCardInfo {
                targets: vec![2, 99],
                name: Some(crate::NameOverride::test_name("Othermon")),
                colors: vec![],
                base_dp: None,
                duration: d,
            },
            1,
            Landing::Short,
        ),
        partial(
            "GrantAllianceExtra — one of two recipients is not on the board",
            |_| {},
            crate::OpData::GrantAllianceExtra {
                targets: vec![2, 99],
                count: 1,
                duration: d,
            },
            1,
            Landing::Short,
        ),
        partial(
            "ReturnDigivolutionCardsToDeckBottom — one of two positions is not a digivolution card",
            |g| stacked(g, "T-LV4"),
            crate::OpData::ReturnDigivolutionCardsToDeckBottom {
                order: PlacementOrder::Choose,
                host: 2,
                cards: crate::UnderCardSetData::Chosen(
                    vec![0, 5]
                        .into_iter()
                        .map(|position| crate::SelectedUnderCardData::test_selected(2, position))
                        .collect(),
                ),
            },
            1,
            Landing::Short,
        ),
        partial(
            "TrashDigivolutionAt — one of two positions is not a digivolution card",
            |g| stacked(g, "T-LV4"),
            crate::OpData::TrashDigivolutionAt {
                iid: 2,
                stack_indices: vec![0, 5]
                    .into_iter()
                    .map(|position| crate::SelectedUnderCardData::test_selected(2, position))
                    .collect(),
                count: None,
            },
            1,
            Landing::Short,
        ),
        partial(
            "TrashTopDigivolution — asked for two, the host carries one",
            |g| stacked(g, "T-LV4"),
            crate::OpData::TrashTopDigivolution { iid: 2, count: 2 },
            1,
            Landing::Short,
        ),
        partial(
            "TrashBottomDigivolution — asked for two, the host carries one",
            |g| stacked(g, "T-LV4"),
            crate::OpData::TrashBottomDigivolution {
                iid: 2,
                count: Declared::Fixed(2),
            },
            1,
            Landing::Short,
        ),
        partial(
            "TrashChosenDigivolution — asked for two, the host carries one",
            |g| stacked(g, "T-LV4"),
            crate::OpData::TrashChosenDigivolution {
                iid: 2,
                count: Declared::Fixed(2),
                digiburst: false,
                selected: None,
            },
            1,
            Landing::Short,
        ),
        // Q1923: both cards are offered and both are picked (two candidates for two is forced);
        // the guarded one stays, so the count is what the guard let through.
        partial(
            "TrashChosenDigivolution — one of the two cards picked is guarded",
            |g| {
                stacked(g, "T-FILL");
                stacked(g, "T-UGUARD");
            },
            crate::OpData::TrashChosenDigivolution {
                iid: 2,
                count: Declared::Fixed(2),
                digiburst: false,
                selected: None,
            },
            1,
            Landing::Short,
        ),
        // §16-12: the peel stops at the level floor, and stopping early is the rule working.
        partial(
            "DeDigivolve — the level floor stops the peel after one card (§16-12)",
            opponent_stacked,
            crate::OpData::DeDigivolve { iid: 10, max: 3 },
            1,
            Landing::Whole,
        ),
        partial(
            "CreateToken — every token asked for is minted",
            |_| {},
            crate::OpData::CreateToken {
                player: 0,
                token: "T-TOKEN".into(),
                count: 2,
            },
            2,
            Landing::Whole,
        ),
        // A count op is complete against what it ASKED for, and a request for none has nothing
        // to be complete against.
        partial(
            "CreateToken — a request for no tokens mints none",
            |_| {},
            crate::OpData::CreateToken {
                player: 0,
                token: "T-TOKEN".into(),
                count: 0,
            },
            0,
            Landing::Short,
        ),
        // Q4859: "as many as possible" is measured against the named cards the host actually
        // holds, CAPPED at what the op asked for — three copies under the host and a request for
        // one is the whole op, not a third of it.
        Partial {
            // §15-10: one of the three is the player's pick, so this case answers it.
            answers: vec![Answer::Indices(vec![0])],
            ..partial(
                "PlayUpToNNamedFromDigivolution — one asked for, three of the name under the host",
                |g| {
                    for _ in 0..3 {
                        stacked(g, "T-FILL");
                    }
                },
                crate::OpData::PlayUpToNNamedFromDigivolution {
                    host: 2,
                    name: "Fillmon".into(),
                    count: 1,
                    optional: false,
                    pick: NAMED_PICK.clone(),
                },
                1,
                Landing::Whole,
            )
        },
        // Reveal completeness is reported by BeginReveal; this play reports its selected card.
        partial(
            "PlayRevealedCardWithPayment — its selected card plays even when the reveal came up short",
            revealed_setup(|g| g.players[0].deck = vec!["T-FILL".into(); 3], 0, 5),
            crate::OpData::PlayRevealedCardWithPayment {
                batch: RevealBatch::new(0),
                offset: DeckOffset(0),
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                enters_suspended: false,
            },
            1,
            Landing::Whole,
        ),
    ]
}

/// One board on which an op puts an instance on the field, and the zone it lands in.
pub(super) struct Identity {
    pub name: &'static str,
    pub setup: Setup,
    pub op: Op,
    pub answers: Vec<Answer>,
    pub lands_in: FieldZone,
}

fn identity(
    name: &'static str,
    setup: impl Fn(&mut Game) + 'static,
    op: Op,
    lands_in: FieldZone,
) -> Identity {
    Identity {
        name,
        setup: Box::new(setup),
        answers: if matches!(
            &op,
            crate::OpData::DnaDigivolve { .. }
                | crate::OpData::DnaDigivolveFromTrash { .. }
                | crate::OpData::DnaDigivolveMixedZone { .. }
                | crate::OpData::BlastDnaDigivolve { .. }
        ) {
            vec![Answer::Indices(vec![0, 1])]
        } else {
            vec![]
        },
        op,
        lands_in,
    }
}

/// The iids in `zone`, both sides.
fn iids_in(g: &Game, zone: FieldZone) -> Vec<Iid> {
    g.players
        .iter()
        .flat_map(|pl| match zone {
            FieldZone::Battle => pl.battle.iter().map(|i| i.iid).collect::<Vec<_>>(),
            FieldZone::Breeding => pl.breeding.iter().map(|i| i.iid).collect::<Vec<_>>(),
        })
        .collect()
}

/// Every op that puts an instance on the field, on a board where it does.
pub(super) fn identity_cases() -> Vec<Identity> {
    let battle = FieldZone::Battle;
    let breeding = FieldZone::Breeding;
    vec![
        identity(
            "PlayCardFromZone",
            |g| g.players[0].hand = vec!["T-FILL".into()],
            crate::OpData::PlayCardFromZone {
                player: 0,
                zone: Zone::Hand,
                index: 0,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            },
            battle,
        ),
        identity(
            "PlayUnderCardAsDigimon",
            |g| stacked(g, "T-LV4"),
            crate::OpData::PlayUnderCardAsDigimon {
                card: crate::SelectedUnderCardData::test_selected(2, 0),
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
            },
            battle,
        ),
        identity(
            "PlayUnderCardAsTamer",
            |g| stacked(g, "T-TAMER"),
            crate::OpData::PlayUnderCardAsTamer {
                card: crate::SelectedUnderCardData::test_selected(2, 0),
                payment: Payment::WithoutPaying,
            },
            battle,
        ),
        identity(
            "PlayUnderTamerCardAsDigimon",
            |g| tamer_with(g, &["T-FILL"]),
            crate::OpData::PlayUnderTamerCardAsDigimon {
                card: crate::SelectedUnderCardData::test_selected(3, 0),
            },
            battle,
        ),
        identity(
            "DnaDigivolve",
            |g| {
                g.players[0].hand = vec!["T-DNA".into()];
                g.players[0].battle.push(inst(5, &["T-FILL"]));
            },
            crate::OpData::DnaDigivolve {
                hand_idx: 0,
                sources: [2, 5],
                then: None,
            },
            battle,
        ),
        identity(
            "DnaDigivolveFromTrash",
            |g| {
                g.players[0].trash = vec!["T-DNA".into()];
                g.players[0].battle.push(inst(5, &["T-FILL"]));
            },
            crate::OpData::DnaDigivolveFromTrash {
                trash_idx: 0,
                sources: [2, 5],
            },
            battle,
        ),
        identity(
            "DnaDigivolveMixedZone",
            |g| {
                g.players[0].hand = vec!["T-DNA".into()];
                g.players[0].trash = vec!["T-FILL".into()];
            },
            crate::OpData::DnaDigivolveMixedZone {
                hand_index: 0,
                sources: [
                    crate::DnaSourceData::Field(2),
                    crate::DnaSourceData::Trash(0),
                ],
            },
            battle,
        ),
        identity(
            "BlastDnaDigivolve",
            |g| g.players[0].hand = vec!["T-DNA".into(), "T-FILL".into()],
            crate::OpData::BlastDnaDigivolve {
                hand_index: 0,
                field_source: 2,
                hand_source: 1,
            },
            battle,
        ),
        identity(
            "DigiXrosFromTrash",
            |g| {
                g.players[0].trash = vec!["T-XROS".into()];
                g.players[0].hand = vec!["T-FILL".into()];
            },
            crate::OpData::DigiXrosFromTrash {
                player: 0,
                trash_idx: 0,
                materials: vec![crate::XrosMaterialData::Hand(0)],
            },
            battle,
        ),
        identity(
            "HatchDigiEgg",
            |g| g.players[0].egg_deck = vec!["T-EGG".into()],
            crate::OpData::HatchDigiEgg { player: 0 },
            breeding,
        ),
        identity(
            "PlayHandCardToBreeding",
            |g| g.players[0].hand = vec!["T-FILL".into()],
            crate::OpData::PlayHandCardToBreeding {
                player: 0,
                hand_index: 0,
                payment: Payment::WithoutPaying,
            },
            breeding,
        ),
        identity(
            "PlayTrashCardToBreeding",
            |g| g.players[0].trash = vec!["T-FILL".into()],
            crate::OpData::PlayTrashCardToBreeding {
                player: 0,
                trash_index: 0,
                payment: Payment::WithoutPaying,
            },
            breeding,
        ),
        identity(
            "PlaceOptionFromTrashInBattle",
            |g| g.players[0].trash = vec!["T-OPT".into()],
            crate::OpData::PlaceOptionFromTrashInBattle {
                player: 0,
                index: 0,
            },
            battle,
        ),
        identity(
            "PlaceOptionFromHandInBattle",
            |g| g.players[0].hand = vec!["T-OPT".into()],
            crate::OpData::PlaceOptionFromHandInBattle {
                player: 0,
                hand_index: 0,
            },
            battle,
        ),
        // The one op whose instance already existed: it names the one it moved.
        identity(
            "MoveBreedingToBattle",
            |g| g.players[0].breeding.push(inst(20, &["T-FILL"])),
            crate::OpData::MoveBreedingToBattle { player: 0 },
            battle,
        ),
        identity(
            "CreateToken",
            |_| {},
            crate::OpData::CreateToken {
                player: 0,
                token: "T-TOKEN".into(),
                count: 2,
            },
            battle,
        ),
        identity(
            "PlayFromRevealed",
            revealed_setup(|_| {}, 0, 1),
            crate::OpData::PlayRevealedCardWithPayment {
                batch: RevealBatch::new(0),
                offset: DeckOffset(0),
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                enters_suspended: false,
            },
            battle,
        ),
        identity(
            "PlayUpToNNamedFromDigivolution",
            |g| stacked(g, "T-FILL"),
            crate::OpData::PlayUpToNNamedFromDigivolution {
                host: 2,
                name: "Fillmon".into(),
                count: 1,
                optional: false,
                pick: NAMED_PICK.clone(),
            },
            battle,
        ),
        identity(
            "PlayLinkCardAsDigimon",
            |g| linked(g, &["T-LINK"]),
            crate::OpData::PlayLinkCardAsDigimon {
                host: 2,
                link_index: 0,
            },
            battle,
        ),
        identity(
            "PlaySecurityCardSelf",
            |g| g.players[0].security = vec![SecCard::down("T-FILL".into())],
            crate::OpData::PlaySecurityCardSelf {
                player: 0,
                index: 0,
            },
            battle,
        ),
    ]
}

// ───────────────────────────── the runs ─────────────────────────────

/// Apply `op` as p0's `T-SRC` effect on `g`; hand back the batch report and the refusals.
fn run(
    reg: &Registry,
    g: &mut Game,
    op: Op,
    controller: Pid,
    answers: &[Answer],
) -> (Applied, Vec<Refusal>) {
    let mut sim = Sim::new(g, reg, answers);
    match &op {
        Op::PlaceThisSecurityCardUnder { card, .. } => {
            sim.decisions
                .authorize_card_use(None, ZoneId::Security(card.owner), card.reference)
        }
        Op::PlaceEggDeckTopAsTopDigivolution { egg, .. } => {
            sim.decisions
                .authorize_card_use(None, ZoneId::EggDeck(egg.owner), egg.reference)
        }
        _ => {}
    }
    let applied = sim
        .apply_sequence(
            vec![op],
            Some(EffectSource::effect("T-SRC", BoxIdx::Effect(0))),
            controller,
            0,
        )
        .expect("no pause");
    let refusals = sim.refusals.clone();
    (applied, refusals)
}

/// A blocked op reports `Failed` and records the reason the refusing line tested — and the
/// census classifies every such op as guarded-with-a-case.
#[test]
fn every_blocked_case_reports_failed_with_its_reason() {
    let reg = registry();
    for case in blocked_cases() {
        assert!(
            matches!(&case.op, crate::OpData::Simultaneous(_))
                || matches!(blocking(&case.op), Blocking::GuardedWithACase),
            "{}: has a case here, but the census says: {}",
            case.name,
            blocking(&case.op).detail()
        );
        let mut g = board();
        (case.setup)(&mut g);
        let (applied, refusals) = run(
            &reg,
            &mut g,
            case.op.clone(),
            case.controller,
            &case.answers,
        );
        assert!(
            !applied.took_effect(0),
            "{}: a blocked {:?} must report Failed, got {:?}",
            case.name,
            case.op,
            applied.reports()
        );
        match &case.refusal {
            Some(want) => assert!(
                refusals.contains(want),
                "{}: expected the refusal {want:?}, recorded {refusals:?}",
                case.name
            ),
            // A declined path or an already-terminal game does not enter a refusing handler.
            None => assert!(
                refusals.is_empty(),
                "{}: a declined \"may\" refuses nothing: {refusals:?}",
                case.name
            ),
        }
    }
}

/// A link card and a card stored under a Tamer are not the host's digivolution cards, so the
/// refusal an empty one records must not wear the "this Digimon has no digivolution cards"
/// sentence `NoEffectReason::from_fail` draws for [`FailReason::NothingToActOn`]. The reason
/// these sites record maps to no sentence at all.
#[test]
fn an_empty_link_or_tamer_pile_is_never_reported_as_missing_digivolution_cards() {
    let reg = registry();
    let sites = [
        crate::OpData::TrashLinks {
            iid: 2,
            amount: LinkTrashAmount::Exact(1),
            picked: false,
        },
        crate::OpData::TrashLinkAt { iid: 2, index: 0 },
        crate::OpData::PlaceLinkCardUnder {
            iid: 2,
            picked: false,
        },
        crate::OpData::TrashUnderTamerFacedownBottom { tamer: 3 },
        crate::OpData::PlayUnderTamerCardAsDigimon {
            card: crate::SelectedUnderCardData::test_selected(3, 0),
        },
        crate::OpData::PlaceUnderTamerStackCardUnderDigimon {
            card: crate::SelectedUnderCardData::test_selected(3, 0),
            dest_host: 2,
            bottom: true,
        },
        crate::OpData::StagePlayUnderTamerCards {
            order: PlacementOrder::Choose,
            player: 0,
            sources: vec![(3, 0)]
                .into_iter()
                .map(|(host, position)| crate::SelectedUnderCardData::test_selected(host, position))
                .collect(),
        },
    ];
    for op in sites {
        let mut g = board();
        tamer_with(&mut g, &[]);
        let (applied, refusals) = run(&reg, &mut g, op.clone(), 0, &[]);
        assert!(!applied.took_effect(0), "{op:?}: the empty pile blocks it");
        assert!(
            !refusals.is_empty()
                && refusals
                    .iter()
                    .all(|r| r.reason != FailReason::NothingToActOn),
            "{op:?}: an empty link / Tamer pile is not a missing digivolution card: {refusals:?}"
        );
        for r in refusals {
            assert_eq!(
                NoEffectReason::from_fail(r.reason),
                None,
                "{op:?}: the reason recorded here carries no player-facing sentence"
            );
        }
    }
}

/// The same ops on a board where they work report `Took` and refuse nothing — a handler that
/// answers `Failed` to everything would pass the test above.
#[test]
fn every_working_case_reports_took() {
    let reg = registry();
    for case in working_cases() {
        let mut g = board();
        (case.setup)(&mut g);
        let (applied, refusals) = run(
            &reg,
            &mut g,
            case.op.clone(),
            case.controller,
            &case.answers,
        );
        assert!(
            applied.took_effect(0),
            "{}: {:?} should have taken effect, got {:?} (refusals {refusals:?})",
            case.name,
            case.op,
            applied.reports()
        );
        assert!(
            refusals.is_empty(),
            "{}: an op that did what it says refuses nothing: {refusals:?}",
            case.name
        );
    }
}

/// A count op reports the number that really landed, and whether that was the amount it asked
/// for — a "for each card trashed" reader and a cost reader get their own answers from one report.
#[test]
fn every_partial_landing_reports_its_count_and_its_completeness() {
    let reg = registry();
    // Every case is judged, so one wrong report does not hide the others.
    let mut wrong: Vec<String> = Vec::new();
    for case in partial_cases() {
        let mut g = board();
        (case.setup)(&mut g);
        let (applied, refusals) = run(&reg, &mut g, case.op.clone(), 0, &case.answers);
        if applied.count(0) != case.count {
            wrong.push(format!(
                "{}: {:?} must report {} really landed, got {:?}",
                case.name,
                case.op,
                case.count,
                applied.reports()
            ));
        }
        match case.landing {
            Landing::Short if applied.took_effect(0) => wrong.push(format!(
                "{}: fewer than asked landed, so the op did not do what it says: {:?}",
                case.name,
                applied.reports()
            )),
            Landing::Whole if !applied.took_effect(0) => wrong.push(format!(
                "{}: what landed is the whole op: {:?} (refusals {refusals:?})",
                case.name,
                applied.reports()
            )),
            Landing::Short | Landing::Whole => {}
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// An op that puts an instance on the field names it — exactly the instance(s) the landing zone
/// gained, so a continuation reads "that Digimon" off the report instead of diffing the board.
#[test]
fn every_identity_case_names_the_instance_the_board_gained() {
    let reg = registry();
    let mut wrong: Vec<String> = Vec::new();
    for case in identity_cases() {
        let mut g = board();
        (case.setup)(&mut g);
        let before = iids_in(&g, case.lands_in);
        let (applied, refusals) = run(&reg, &mut g, case.op.clone(), 0, &case.answers);
        let gained: Vec<Iid> = iids_in(&g, case.lands_in)
            .into_iter()
            .filter(|iid| !before.contains(iid))
            .collect();
        assert!(
            !gained.is_empty(),
            "{}: the zone gained nothing (refusals {refusals:?})",
            case.name
        );
        if applied.played() != gained {
            wrong.push(format!(
                "{}: {:?} must name the instance(s) {gained:?} the {:?} area gained, got {:?}",
                case.name,
                case.op,
                case.lands_in,
                applied.reports()
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The one op whose text offers two destinations says which one the card reached; a blocked one
/// names none.
#[test]
fn a_returned_digivolution_card_reports_where_it_went() {
    let reg = registry();
    for (name, to_deck_bottom, expected) in [
        ("to the hand", false, Some(CardDestination::Hand)),
        (
            "to the deck bottom",
            true,
            Some(CardDestination::DeckBottom),
        ),
    ] {
        let mut g = board();
        stacked(&mut g, "T-LV4");
        let (applied, _) = run(
            &reg,
            &mut g,
            crate::OpData::ReturnDigivolutionCardToHand {
                card: crate::SelectedUnderCardData::test_selected(2, 0),
                to_deck_bottom,
            },
            0,
            &[],
        );
        assert_eq!(
            applied.destination(0),
            expected,
            "{name}: {:?}",
            applied.reports()
        );
        assert!(applied.took_effect(0), "{name}: the card moved");
    }
    // No digivolution card under the host: nothing moved, so no destination.
    let mut g = board();
    let (applied, _) = run(
        &reg,
        &mut g,
        crate::OpData::ReturnDigivolutionCardToHand {
            card: crate::SelectedUnderCardData::test_selected(2, 0),
            to_deck_bottom: false,
        },
        0,
        &[],
    );
    assert_eq!(applied.destination(0), None, "{:?}", applied.reports());
    assert!(!applied.took_effect(0));
}
