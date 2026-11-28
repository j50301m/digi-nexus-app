//! BT25-092 Asuna Shiroki.
//! tamer; purple; play cost 4; level none; DP none.
//! Traits: TS.
//! Form: none. Attribute: none.
//! Digivolve:
//! None.
//! Effect:
//! [Start of Your Main Phase] By trashing 1 card with [Three Musketeers] in its text or the [TS] trait from your hand, ＜Draw 1＞ and gain 1 memory.[Main] By suspending this Tamer and trashing 1 Option card from your hand or your Digimon's digivolution cards, 1 of your Digimon may digivolve into a Digimon card with [Three Musketeers] in its text or the [TS] trait in the hand or trash with the cost reduced by 1.
//! Inherited:
//! None.
//! Security:
//! [Security] Play this card without paying the cost.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_092::COST_PICK;
use crate::decision::prompt::catalog::bt25_092::MAIN_GATE;
use crate::decision::prompt::catalog::bt25_092::SOM_GATE;
use crate::decision::prompt::catalog::bt25_092::SOM_PICK;

use crate::decision::prompt::catalog::bt25_092::HOST_PICK;
use crate::decision::prompt::catalog::bt25_092::INTO_PICK;

/// "a card with [Three Musketeers] in its text or the [TS] trait".
fn musketeers_text_or_ts(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt25_092::TEXT_THREEMUSKETEERS.matches(&d)
        || crate::card_query::catalog::bt25_092::TRAIT_EXACT_1.matches(&d)
}

/// The digivolve target pool: a DIGIMON card matching [`musketeers_text_or_ts`].
fn musketeers_or_ts_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && musketeers_text_or_ts(d)
}

/// Where the [Main] Option-trash cost comes from.
#[derive(Clone)]
enum OptSrc {
    Hand,
    Dv { host: Iid, stack_index: usize },
}

/// The [Main] cost pool: Option cards in the hand + Option cards among any of your battle
/// Digimon's digivolution cards (strictly below the top).
fn option_cost_candidates(ctx: &Ctx) -> Vec<(OptSrc, CardId)> {
    let mut cands: Vec<(OptSrc, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(|d| d.is_option_card()))
        .map(|(_, c)| (OptSrc::Hand, c.clone()))
        .collect();
    // "your Digimon's digivolution cards" — under-cards of battle-area DIGIMON hosts.
    for inst in ctx.game.battle(ctx.controller) {
        let is_digimon_host =
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_digimon());
        if !is_digimon_host {
            continue;
        }
        for (si, source_id, d) in inst.under_cards_with_ids(ctx.registry) {
            if d.is_option_card() {
                cands.push((
                    OptSrc::Dv {
                        host: inst.iid(),
                        stack_index: si,
                    },
                    source_id.to_string(),
                ));
            }
        }
    }
    cands
}

/// Where a digivolve into-card sits.
#[derive(Clone)]
enum IntoSrc {
    Hand(usize),
    Trash(usize),
}

/// The into-card pool for one `host`: the hand and trash slots the engine offers, narrowed to the
/// [Three Musketeers]-text / [TS] Digimon cards this card prints. Each zone asks on the axes its
/// own op declares.
fn into_candidates(ctx: &Ctx, host: Iid) -> Vec<(IntoSrc, CardId)> {
    let mut cands: Vec<(IntoSrc, CardId)> = Vec::new();
    for i in ctx.effect_digivolve_candidates(
        &host,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt25_092::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &musketeers_or_ts_digimon,
    ) {
        if let Some(c) = ctx.game.own_hand().get(i) {
            cands.push((IntoSrc::Hand(i), c.clone()));
        }
    }
    for i in ctx.effect_digivolve_candidates(
        &host,
        CardZone::Trash,
        &crate::effect_evolution::catalog::bt25_092::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &musketeers_or_ts_digimon,
    ) {
        if let Some(c) = ctx.game.trash(ctx.controller).get(i) {
            cands.push((IntoSrc::Trash(i), c.clone()));
        }
    }
    cands
}

/// Your battle Digimon with ≥1 valid into-card.
fn digivolve_hosts(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|h| !into_candidates(ctx, h.clone()).is_empty())
        .collect()
}

/// §15-8-4-4-1: declaration requires a payable cost, not a usable benefit.
fn main_available(ctx: &Ctx) -> bool {
    let Some(me) = ctx.self_iid.clone() else {
        return false;
    };
    !is_suspended(ctx.game, &me)
        && !ctx.restricted(&me, Restriction::Suspend)
        && option_cost_candidates(ctx)
            .iter()
            .any(|(src, _)| match src {
                OptSrc::Hand => true,
                OptSrc::Dv { host, stack_index } => {
                    under_card_can_pay_trash_cost(ctx, host, *stack_index)
                }
            })
}

/// `[Start of Your Main Phase]`: the gated hand trash → ＜Draw 1＞ + gain 1 memory.
const START_OF_MAIN_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&SOM_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| musketeers_text_or_ts(d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &SOM_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;

        Ok(Outcome::Sequence(vec![
            Op::Draw { player: p, n: 1 },
            Op::GainMemory {
                player: p,
                delta: 1,
            },
        ]))
    }),
});

/// `[Main]`: suspend this Tamer + trash 1 Option (hand or under a Digimon), then 1 of your
/// Digimon may digivolve into a hand/trash [Three Musketeers]-text-or-[TS] Digimon card at −1.
static MAIN_ACTION_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&MAIN_GATE),
    payment: CostPlan::Prepared(IndependentCosts::new(
        CostStep::suspend_self(),
        CostStep::material(SuspendMaterial::TrashOwnCard {
            sources: CostTrashSources::HandOrDigivolution,
            accept: |d| d.is_option_card(),
            prompt: &COST_PICK,
        }),
    )),
    benefit: &EffectStage::Process(|ctx, _| then_digivolve_at_one(ctx)),
});

// The cost is already paid; declining this choice does not refund it.
fn then_digivolve_at_one(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let hosts = digivolve_hosts(ctx);
    // A cost-less "may" with no candidate at all is skipped silently (the cost is already paid).
    if hosts.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(host) = ctx
        .pick_from_iids_prompt(hosts, 0, 1, &HOST_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let into = into_candidates(ctx, host.clone());
    let opts: Vec<CardId> = into.iter().map(|(_, c)| c.clone()).collect();
    let zones = into
        .iter()
        .map(|(src, _)| match src {
            IntoSrc::Hand(_) => CardZone::Hand,
            IntoSrc::Trash(_) => CardZone::Trash,
        })
        .collect();
    let Some((src, _)) = ctx
        .pick_from_cards_zoned_prompt(opts, zones, 1, 1, &INTO_PICK)?
        .first()
        .and_then(|&j| into.get(j).cloned())
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(match src {
        IntoSrc::Hand(hand_index) => vec![Op::EffectDigivolveFromHand {
            controller: p,
            target: host,
            hand_index,
            payment: Payment::PrintedCost { discount: 1 },
            requirements: crate::effect_evolution::catalog::bt25_092::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }],
        IntoSrc::Trash(trash_index) => vec![Op::EffectDigivolveFromTrash {
            controller: p,
            target: host,
            trash_index,
            payment: Payment::PrintedCost { discount: 1 },
            requirements: crate::effect_evolution::catalog::bt25_092::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }],
    }))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-092",
    name: "城木明日奈",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::TS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わず登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] By trashing 1 card with [Three Musketeers] in its text or the [TS] trait from your hand, ＜Draw 1＞ and gain 1 memory.",
                "【自分のメインフェイズ開始時】自分の手札から、「三銃士」の記述があるカードか特徴「TS」を持つカード1枚を破棄することで、≪1ドロー≫、メモリー+1。",
                "【我方主要階段開始時】從我方手牌中，廢除1張有記載「三槍手」的卡片或擁有「TS」特徵的卡片，《1抽》、記憶體+1。",
                "【我方的主要阶段开始时】可从我方的手牌中，丢弃1张记述有“三枪手”的卡牌或拥有“TS”特征的卡牌，并《抽1张卡》，且内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] By suspending this Tamer and trashing 1 Option card from your hand or your Digimon's digivolution cards, 1 of your Digimon may digivolve into a Digimon card with [Three Musketeers] in its text or the [TS] trait in the hand or trash with the cost reduced by 1.",
                "【メイン】このテイマーをレストさせ、自分の手札かデジモンの進化元から、オプションカード1枚を破棄することで、自分のデジモン1体を手札/トラッシュの「三銃士」の記述があるか特徴「TS」を持つデジモンカードに支払うコスト-1で進化できる。",
                "【主要】使此馴獸師休息、從我方手牌中或從數碼寶貝的進化元中，廢除1張行動卡，我方1隻數碼寶貝可以耗費消耗值-1進化成手牌/廢卡區中有記載「三槍手」或擁有「TS」特徵的數碼寶貝卡。",
                "【主要】可将此驯兽师转换为休息状态，然后从我方手牌中或我方数码宝贝的进化源中，丢弃1张选项卡牌，并可以将我方1只数码宝贝以需支付的费用-1进化成手牌/废弃区中记述有“三枪手”或拥有“TS”特征的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::StartOf(Phase::Main),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &START_OF_MAIN_STAGES,
            },
        ),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtActivation(main_available)),
                stages: &MAIN_ACTION_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // Lv.3 host.
    static HOST3: CardDef = CardDef {
        number: "T-H3",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Lv.4 [TS] Digimon whose line accepts a Lv.3 purple (cost 2).
    static TS4: CardDef = CardDef {
        number: "T-TS4",
        name: "Tsfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static OPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Someoption",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static TS_CARD: CardDef = CardDef {
        number: "T-TSC",
        name: "Tscardmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &HOST3, &TS4, &OPT, &TS_CARD, &FILLER])
    }

    // [Start of Your Main Phase]: trash the [TS] hand card → draw 1 + gain 1 memory. A non-[TS],
    // non-Musketeers hand card is not a candidate (no prompt when it is the only card).
    #[test]
    fn start_of_main_trash_draws_and_gains_memory() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT25-092"]));
        g.players[0].hand = vec!["T-TSC".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::AwaitDecision);
        // gate
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle); // T-TSC
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-TSC"),
            "the [TS] card trashed"
        );
        assert_eq!(c.players[0].hand.len(), 1, "＜Draw 1＞ (trashed 1, drew 1)");
        assert_eq!(c.memory, 4, "gained 1 memory");
        // No qualifying hand card → no prompt at all.
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT25-092"]));
        g.players[0].hand = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::AdvancePhase),
            StepResult::Idle,
            "no candidate → no gate"
        );
        assert_eq!(e.committed().memory, 3);
    }

    // [Main], trash branch: suspend + trash the hand Option → the host digivolves into the trash
    // [TS] Digimon, line cost 2 − 1 = 1 paid.
    #[test]
    fn main_suspends_trashes_option_and_digivolves_from_trash() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT25-092"]));
        g.players[0].battle.push(inst(2, &["T-H3"]));
        g.players[0].hand = vec!["T-OPT".into()];
        g.players[0].trash = vec!["T-TS4".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![2])),
            };
        }
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("tamer");
        assert!(tamer.suspended, "the Tamer was suspended (cost)");
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-OPT"),
            "the Option was trashed (cost)"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-TS4"),
            "the host digivolved into the trash [TS] Digimon"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-TS4"),
            "the trash copy was consumed"
        );
        assert_eq!(c.memory, 4, "line cost 2 reduced by 1 → 1 paid");
    }

    // The cost shifts hand indices before the digivolution is selected.
    #[test]
    fn main_hand_branch_shifts_index_and_discounts() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT25-092"]));
        g.players[0].battle.push(inst(2, &["T-H3"]));
        g.players[0].hand = vec!["T-OPT".into(), "T-TS4".into()]; // cost idx 0 < into idx 1
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![2])),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-TS4"),
            "the host digivolved into the HAND [TS] Digimon (read on the post-cost hand)"
        );
        assert_eq!(c.memory, 4, "line cost 2 − 1 = 1 paid");
        assert_eq!(
            c.next_digivolve_discount, 0,
            "Q6435: the effect does not leave a discount for another digivolution"
        );
    }

    // §15-7-4: declining the gate suspends nothing and trashes no Option.
    #[test]
    fn declining_the_main_gate_pays_nothing() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT25-092"]));
        g.players[0].battle.push(inst(2, &["T-H3"]));
        g.players[0].hand = vec!["T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline the gate
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "the Tamer stayed unsuspended"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-OPT"),
            "the Option cost card stayed in hand"
        );
    }

    // [Security] (effect index 2): the checked Tamer plays itself for free.
    #[test]
    fn security_plays_free() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -5; // P0-VIEW axis: player 1 acts → negative
        g.next_iid = 40;
        g.players[1].battle.push(inst(9, &["T-FILL"]));
        g.players[0].security = vec![SecCard::down("BT25-092".into())];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT25-092")),
            "Asuna entered play for free from security"
        );
        assert!(c.players[0].security.is_empty(), "the check consumed it");
        assert_eq!(c.memory, -5, "free play — no memory moved");
    }

    // §4-6 / Q6404: either off-field location makes the real DUAL a payable Option.
    #[test]
    fn actual_085_hand_and_under_enable_main_and_pay_both_costs() {
        let reg = Registry::new(vec![
            &CARD,
            &crate::cards::card_bt25_083::CARD,
            &crate::cards::card_bt25_085::CARD,
            &crate::cards::card_st1_03::CARD,
        ]);
        for from_hand in [false, true] {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = 5;
            g.next_iid = 40;
            g.players[0].battle.push(inst(1, &["BT25-092"]));
            g.players[0].battle.push(inst(2, &["ST1-03", "BT25-083"]));
            g.players[0].hand = vec!["ST1-03".into()];
            let action = Action::ActivateMain { iid: 1 };
            assert!(
                !legal_actions(&g, &reg)
                    .expect("board query settles")
                    .contains(&action),
                "no Option cost yet"
            );
            if from_hand {
                g.players[0].hand.push("BT25-085".into());
            } else {
                g.players[0].battle[1]
                    .stack_mut()
                    .insert(1, "BT25-085".into());
            }
            assert!(
                legal_actions(&g, &reg)
                    .expect("board query settles")
                    .contains(&action),
                "DUAL alone enables Main"
            );
            let mut e = Engine::new(g, &reg);
            assert_eq!(e.act(action.clone()), StepResult::AwaitDecision);
            assert_eq!(
                e.decision().unwrap().prompt.processing_label.as_ref().or(e
                    .decision()
                    .unwrap()
                    .prompt
                    .label
                    .as_ref()),
                Some(MAIN_GATE.text())
            );
            match e.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChooseCards {
                    options,
                    zones,
                    min,
                    max,
                    ..
                } => {
                    assert_eq!(options, &["BT25-085"]);
                    assert_eq!(
                        zones,
                        &[if from_hand {
                            CardZone::Hand
                        } else {
                            CardZone::Under
                        }]
                    );
                    assert_eq!((*min, *max), (1, 1));
                }
                other => panic!("expected DUAL cost, got {other:?}"),
            }
            // Candidate 0 names original hand/stack index 1, not the plain Digimon at index 0.
            assert_eq!(
                e.answer_choice(Answer::Indices(vec![0])),
                StepResult::AwaitDecision
            );
            assert_eq!(
                e.decision().unwrap().prompt.label.as_ref(),
                Some(HOST_PICK.text())
            );
            assert!(e.game().players[0].battle[0].suspended);
            assert_eq!(
                e.game().players[0].battle[1].stack(),
                ["ST1-03", "BT25-083"]
            );
            assert_eq!(e.game().players[0].hand, ["ST1-03"]);
            assert_eq!(e.game().players[0].trash, ["BT25-085"]);
            e = Engine::restore(e.snapshot(), &reg);
            assert_eq!(e.answer_choice(Answer::Iids(vec![])), StepResult::Idle);
            let c = e.committed();
            assert!(
                c.players[0].battle[0].suspended,
                "declining the benefit refunds neither cost"
            );
            assert_eq!(c.players[0].battle[1].stack(), ["ST1-03", "BT25-083"]);
            assert_eq!(c.players[0].hand, ["ST1-03"]);
            assert_eq!(c.players[0].trash, ["BT25-085"]);
            assert_eq!(c.memory, 5);
            assert_eq!(c.next_digivolve_discount, 0);
            assert!(
                !legal_actions(c, &reg)
                    .expect("board query settles")
                    .contains(&action),
                "the Tamer is now suspended"
            );
            assert!(
                !e.events()
                    .iter()
                    .any(|event| matches!(event, ClientEvent::ProcessingConditionUnmet { .. }))
            );
        }
    }

    // Legality (§15-8-4-4-1): with no Option to trash the [Main] can't be declared.
    #[test]
    fn main_not_offered_without_a_payable_cost() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT25-092"]));
        g.players[0].battle.push(inst(2, &["T-H3"]));
        g.players[0].trash = vec!["T-TS4".into()];
        assert!(
            !crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "no Option cost source → not offered"
        );
    }

    // §15-7-4/-5 (ruling 99): an Option to trash but NOTHING to digivolve into — the [Main] is
    // still offered, and declaring it really pays the whole cost.
    #[test]
    fn main_is_offered_with_no_digivolve_candidate() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT25-092"]));
        g.players[0].battle.push(inst(2, &["T-H3"]));
        g.players[0].hand = vec!["T-OPT".into()]; // the cost only — no into-card anywhere
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "the cost is payable, so the activation is offered"
        );
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // the activation gate
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the suspend half of the cost was paid"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-OPT"),
            "the Option half of the cost was paid"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }
    #[test]
    fn protected_under_option_does_not_block_a_payable_hand_option() {
        let reg = Registry::new(vec![&CARD, &HOST3, &OPT, &crate::cards::card_bt9_109::CARD]);
        let mut game = Game::new();
        game.turn = 0;
        game.phase = Phase::Main;
        game.turn_count = 2;
        game.memory = 5;
        game.players[0].battle.push(inst(1, &["BT25-092"]));
        game.players[0].battle.push(inst(2, &["BT9-109", "T-H3"]));
        let action = Action::ActivateMain { iid: 1 };
        assert!(
            !legal_actions(&game, &reg)
                .expect("board query settles")
                .contains(&action)
        );
        game.players[0].hand = vec!["T-OPT".into()];
        assert!(
            legal_actions(&game, &reg)
                .expect("board query settles")
                .contains(&action)
        );
        let mut engine = Engine::new(game, &reg);
        let mut result = engine.act(action);
        for _ in 0..16 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let decision = engine.decision().unwrap();
            if matches!(
                decision.kind.selection_kind(),
                DecisionKind::ChooseCards { .. }
            ) {
                break;
            }
            let answer = match decision.kind.selection_kind() {
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                other => panic!("unexpected decision: {other:?}"),
            };
            result = engine.answer_choice(answer);
        }
        assert_eq!(
            engine.decision().unwrap().prompt.untrashable_options,
            vec![1]
        );
        assert_eq!(
            engine.answer_choice(Answer::Indices(vec![1])),
            StepResult::AwaitDecision
        );
        assert!(!engine.game().players[0].battle[0].suspended);
        assert_eq!(
            engine.answer_choice(Answer::Indices(vec![0])),
            StepResult::Idle
        );
        assert!(engine.committed().players[0].battle[0].suspended);
        assert_eq!(
            engine.committed().players[0].battle[1].stack(),
            ["BT9-109", "T-H3"]
        );
        assert!(engine.committed().players[0].hand.is_empty());
        assert_eq!(engine.committed().players[0].trash, ["T-OPT"]);
    }
}
