//! BT25-089 Kazuki & Itsuki（カズキ＆イツキ） — Tamer / Green / play cost 4 / [App Driver]·[Appmon] / R.
//! [Effect]
//!   [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.
//!   [Main] By suspending this Tamer, you may link 1 [Appmon] trait Digimon card from your
//!     hand or your Digimon's digivolution cards to 1 of your Digimon with the cost reduced by 2.
//!   [End of Your Turn] [Once Per Turn] 1 of your Digimon may app fuse into a Digimon card in
//!     the hand.
//! [Security] Play this card without paying the cost.
//! (ja) 【自分のメインフェイズ開始時】相手のデジモンがいるなら、メモリー+1。
//!   【メイン】このテイマーをレストさせることで、自分の手札かデジモンの進化元から、特徴
//!   「アプモン」を持つデジモンカード1枚を自分のデジモン1体に支払うコスト-2でリンクできる。
//!   【自分のターン終了時】[ターン1回]自分のデジモン1体を手札のデジモンカードにアプ合体できる。
//!   【セキュリティ】このカードをコストを支払わず登場させる。
//!
//! References: Q5654, Q6422, Q6423, §1-3-9, §10-1, §15-7, §15-7-5, §15-8-4, §15-8-4-4-1, §8-4, §8-4-3.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_089::FUSE_GATE;
use crate::decision::prompt::catalog::bt25_089::FUSE_PICK;
use crate::decision::prompt::catalog::bt25_089::LINK_CARD_PICK;
use crate::decision::prompt::catalog::bt25_089::LINK_GATE;
use crate::decision::prompt::catalog::bt25_089::LINK_HOST_PICK;

/// "[Appmon] trait Digimon card" with a ＜Link＞ box (Q6422) — the link candidate.
fn appmon_digimon_with_link(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt25_089::TRAIT_EXACT_1.matches(&d)
        && d.link().is_some()
}

/// `[Start of Your Main Phase]`: if your opponent has a Digimon, gain 1 memory.
fn start_of_main_gain(ctx: &Ctx) -> RunResult {
    if !controls_field_digimon(ctx.game, ctx.registry, ctx.controller ^ 1, |_| true) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// `[Main]`: by suspending this Tamer, you may link 1 [Appmon] trait Digimon card from your
/// hand or your Digimon's digivolution cards to 1 of your Digimon, cost reduced by 2.
const MAIN_LINK_DISCOUNTED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2 fail-closed: an already-suspended / suspend-restricted Tamer can't pay.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }
        // §15-7-5 (ruling 99): what could be linked is the benefit's own business — the offer stands
        // on the cost alone, and the whole link (card AND host) is chosen on the post-cost board.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&LINK_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            let hosts: Vec<Iid> = ctx.all_digimons(Filter::your_digimon());
            let mut cands: Vec<(LinkCandidate, CardId)> = Vec::new();
            // Hand sources: a card qualifies if ANY host passes its [Link Condition].
            for (i, c) in ctx.game.own_hand().iter().enumerate() {
                if ctx.registry.get(c).is_some_and(appmon_digimon_with_link)
                    && hosts.iter().any(|h| ctx.link_condition_ok(c, p, h))
                {
                    cands.push((LinkCandidate::Hand(i), c.clone()));
                }
            }
            // "your Digimon's digivolution cards" — ANY of your Digimon's below-top stack cards
            // (M19 SourceStack: the supplying Digimon may differ from the link host).
            for inst in ctx.game.battle(p) {
                for (si, source_id, _d) in inst.under_cards_with_ids(ctx.registry) {
                    let c = &source_id.to_string();
                    if ctx.registry.get(c).is_some_and(appmon_digimon_with_link)
                        && hosts.iter().any(|h| ctx.link_condition_ok(c, p, h))
                    {
                        cands.push((
                            LinkCandidate::SourceStack {
                                src: inst.iid(),
                                stack_idx: si,
                            },
                            c.clone(),
                        ));
                    }
                }
            }
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let requests: Vec<_> = cands.iter().map(|(source, _)| source.clone()).collect();
            let Some((position, source)) = ctx
                .choose_link_sources_prompt(
                    ctx.self_iid.clone(),
                    &requests,
                    (0, 1),
                    &LINK_CARD_PICK,
                )?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            let Some((_, card)) = cands.get(position).cloned() else {
                return Ok(Outcome::Nothing);
            };
            let valid_hosts: Vec<Iid> = hosts
                .into_iter()
                .filter(|h| ctx.link_condition_ok(&card, p, h))
                .collect();
            let Some(host) = ctx
                .pick_from_iids_prompt(valid_hosts, 1, 1, &LINK_HOST_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::LinkCard {
                host,
                source,
                discount: 2, // "with the cost reduced by 2" (§1-3-9 floored at 0)
            }]))
        }),
    }),
};

/// The legal app-fusion triples `(hand_index, target, link_from, card)` — the BT21-084 shape.
fn app_fusion_candidates(ctx: &Ctx) -> Vec<(usize, Iid, Iid, CardId)> {
    let p = ctx.controller;
    let my_iids: Vec<Iid> = ctx.game.battle(p).map(|i| i.iid()).collect();
    let mut out: Vec<(usize, Iid, Iid, CardId)> = Vec::new();
    for (hi, card) in ctx.game.own_hand().iter().enumerate() {
        let is_fusion = ctx.registry.get(card).is_some_and(|d| d.has_app_fusion());
        if !is_fusion {
            continue;
        }
        for target in &my_iids {
            for link_from in &my_iids {
                if ctx.app_fusion_payment_allows(AppFuseSource::Hand(hi), target, link_from) {
                    out.push((hi, target.clone(), link_from.clone(), card.clone()));
                }
            }
        }
    }
    out
}

/// `[End of Your Turn][OPT]`: 1 of your Digimon may app fuse into a hand Digimon card.
fn end_of_turn_app_fuse(ctx: &ActivationCtx) -> RunResult {
    let cands = app_fusion_candidates(ctx);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&FUSE_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, _, _, c)| c.clone()).collect();
        let Some(&pos) = ctx.pick_from_cards_prompt(opts, 1, 1, &FUSE_PICK)?.first() else {
            return Ok(Outcome::Nothing);
        };
        let Some(&(hand_index, ref target, ref link_from, _)) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::AppFusionByEffect {
            player: ctx.controller,
            target: target.clone(),
            source: AppFuseSource::Hand(hand_index),
            link_from: link_from.clone(),
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-089",
    name: "カズキ＆イツキ",
    card_type: CardType::Tamer,
    colors: &[Color::Green],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::APP_DRIVER, crate::TypeTrait::APPMON],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[3],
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
                "[Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.",
                "【自分のメインフェイズ開始時】相手のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在對方的數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若对方的场上存在数码宝贝，则内存值+1。",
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
                "[Main] By suspending this Tamer, you may link 1 [Appmon] trait Digimon card from your hand or your Digimon's digivolution cards to 1 of your Digimon with the cost reduced by 2.",
                "【メイン】このテイマーをレストさせることで、自分の手札かデジモンの進化元から、特徴「アプモン」を持つデジモンカード1枚を自分のデジモン1体に支払うコスト-2でリンクできる。",
                "【主要】使此馴獸師休息，從我方手牌中或從數碼寶貝的進化元中，1張擁有「APP獸」特徵的數碼寶貝卡耗費消耗值-2即可與我方1隻數碼寶貝連線。",
                "【主要】可将此驯兽师转换为休息状态，并可以从我方手牌中或我方数码宝贝的进化源中，将1张拥有“应用兽”特征的数码宝贝卡牌以需支付的费用-2与我方1只数码宝贝链接。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターン1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] 1 of your Digimon may app fuse into a Digimon card in the hand.",
                "【自分のターン終了時】[ターン1回]自分のデジモン1体を手札のデジモンカードにアプ合体できる。",
                "【我方回合結束時】［每回合1次］我方1隻數碼寶貝可以APP合體手牌中的數碼寶貝卡。",
                "【我方的回合结束时】[每回合1次]可以将我方1只数码宝贝应用合体成手牌中的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_main_gain(ctx),
            },
        ),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                // §15-8-4-4-1: an activation-type box may only be declared while its cost can be
                // performed — an already-suspended or suspend-locked source cannot pay.
                condition: Some(EffectCondition::AtActivation(|ctx| {
                    ctx.self_iid.clone().is_some_and(|me| {
                        !is_suspended(ctx.game, &me) && !ctx.restricted(&me, Restriction::Suspend)
                    })
                })),
                stages: &MAIN_LINK_DISCOUNTED_STAGES,
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_of_turn_app_fuse(ctx),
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

    // An [Appmon] link card, link cost 3 — the [Main] link candidate.
    static LINKCARD: CardDef = CardDef {
        number: "T-LINK",
        name: "Linkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        link: Some(LinkReq {
            min_level: None,
            traits: &[],
            name: None,
            cost: 3,
            name_exact: None,
            in_text: None,
        }),
        ..CardDef::EMPTY
    };
    // An [Appmon] Digimon card WITHOUT a ＜Link＞ box — Q6422: never a candidate.
    static NOLINK: CardDef = CardDef {
        number: "T-NOLINK",
        name: "Nolinkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    // The link host / app-fusion base.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // An App-Fusion Digimon: fuses onto "Hostmon" carrying "Linkmon" for cost 1.
    static APPFUSE: CardDef = CardDef {
        number: "T-AF",
        name: "AppFusemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        app_fusion: &[AppFusionReq {
            link_card: "Linkmon",
            from_name: "Hostmon",
            cost: 1,
        }],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &LINKCARD, &NOLINK, &HOST, &APPFUSE, &OPP, &FILL,
        ])
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g
    }

    // [Main]: suspend the Tamer, link an [Appmon] card from ANOTHER Digimon's digivolution
    // cards onto the host at cost 3 − 2 = 1 (the M19 cross-stack source). The no-＜Link＞
    // [Appmon] card in hand is never offered (Q6422).
    #[test]
    fn main_links_cross_stack_with_discount() {
        let reg = registry();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-089"], false));
        g.players[0].battle.push(inst(2, &["T-HOST"], false));
        // A fellow Digimon carrying Linkmon as a digivolution card (the cross-stack source).
        g.players[0]
            .battle
            .push(inst(3, &["T-LINK", "T-FILL"], false));
        g.players[0].hand = vec!["T-NOLINK".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.processing_label.clone().or(d.prompt.label.clone());
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm
                    if label.as_ref() == Some(&LINK_GATE) =>
                {
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { options, .. }
                    if label.as_ref() == Some(&LINK_CARD_PICK) =>
                {
                    assert_eq!(
                        options,
                        vec!["T-LINK".to_string()],
                        "Q6422: the no-＜Link＞ Appmon is not offered"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseDigimon { .. } if label.as_ref() == Some(&LINK_HOST_PICK) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 1, "link cost 3 − 2 = 1");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the Tamer suspended as the cost"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.links().to_vec()),
            Some(vec!["T-LINK".to_string()]),
            "Linkmon linked onto the host"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-FILL".to_string()]),
            "the digivolution card left the supplying stack"
        );
    }

    // §15-7-4/-5 (ruling 99): with NOTHING linkable (only the no-＜Link＞ [Appmon] in hand) the
    // gate is still offered, and answering yes really suspends the Tamer.
    #[test]
    fn the_link_gate_is_offered_with_nothing_linkable() {
        let reg = registry();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-089"], false));
        g.players[0].battle.push(inst(2, &["T-HOST"], false));
        g.players[0].hand = vec!["T-NOLINK".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&LINK_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&LINK_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the gate was offered with nothing linkable");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost really was paid"
        );
        assert_eq!(c.memory, 10, "nothing was linked, so no link cost was paid");
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // [End of Your Turn][OPT]: the host (carrying Linkmon) app-fuses into the hand card,
    // paying the §8-4 cost (NOT waived) and consuming the link (§8-4-3).
    #[test]
    fn end_of_turn_app_fusion() {
        let reg = registry();
        let mut g = base();
        g.memory = 2;
        g.players[0].battle.push(inst(1, &["BT25-089"], false));
        let mut host = inst(2, &["T-HOST"], false);
        *host.links_mut() = vec!["T-LINK".into()];
        g.players[0].battle.push(host);
        g.players[0].hand = vec!["T-AF".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].deck = vec!["T-FILL".into(); 3]; // the handover rule draw needs a deck
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.processing_label.clone().or(d.prompt.label.clone());
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm
                    if label.as_ref() == Some(&FUSE_GATE) =>
                {
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } if d.prompt.label.as_ref() == Some(&FUSE_PICK) => {
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-AF"),
            "the host app-fused into the hand card"
        );
        assert!(
            host.links().is_empty(),
            "§8-4-3: the matched link card was consumed"
        );
    }

    // [Security] (effect index 3): the checked Tamer plays itself for free.
    #[test]
    fn security_plays_free() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -5; // P0-VIEW axis: player 1 acts → negative
        g.next_iid = 30;
        g.players[1].battle.push(inst(9, &["T-OPP"], false));
        g.players[0].security = vec![SecCard::down("BT25-089".into())];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT25-089")),
            "Kazuki & Itsuki entered play for free from security"
        );
        assert!(c.players[0].security.is_empty(), "the check consumed it");
        assert_eq!(c.memory, -5, "free play — no memory moved");
    }

    // [Start of Your Main Phase]: gains 1 only while the opponent has a Digimon.
    #[test]
    fn start_of_main_gain_needs_opponent_digimon() {
        let reg = registry();
        // With an opponent Digimon: +1.
        let mut g = base();
        g.phase = Phase::Breeding;
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["BT25-089"], false));
        g.players[1].battle.push(inst(9, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 4, "opponent Digimon present → +1");

        // Without one: nothing.
        let mut g = base();
        g.phase = Phase::Breeding;
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["BT25-089"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "no opponent Digimon → no gain");
    }

    // §15-7-2: a suspended Tamer offers no [Main] link (fail-closed, no activation payload).
    #[test]
    fn suspended_tamer_main_is_a_noop() {
        let reg = registry();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-089"], true));
        g.players[0].battle.push(inst(2, &["T-HOST"], false));
        g.players[0].hand = vec!["T-LINK".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::Idle,
            "no gate — the suspend cost is unpayable"
        );
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.links().is_empty()),
            "nothing linked"
        );
    }

    fn suspend_locked(mut i: Instance) -> Instance {
        i.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        i
    }

    // §15-8-4-4-1: an activation-type box is not declarable while its cost cannot be performed.
    #[test]
    fn main_not_offered_while_suspend_locked() {
        let reg = registry();
        let mut g = base();
        g.players[0]
            .battle
            .push(suspend_locked(inst(1, &["BT25-089"], false)));
        g.players[0].battle.push(inst(2, &["T-HOST"], false));
        g.players[0]
            .battle
            .push(inst(3, &["T-LINK", "T-FILL"], false));
        g.players[0].hand = vec!["T-NOLINK".into()];
        let legal = crate::legal_actions(&g, &reg).expect("board query settles");
        assert!(
            !legal
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
            "a suspend-locked Digimon cannot declare the [Main]: {legal:?}"
        );
    }

    // 「リンクできる」: once the Tamer is suspended the link may still be declined.
    #[test]
    fn paying_then_declining_the_link_keeps_the_suspend_paid() {
        let reg = registry();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-089"], false));
        g.players[0].battle.push(inst(2, &["T-HOST"], false));
        g.players[0]
            .battle
            .push(inst(3, &["T-LINK", "T-FILL"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut declined = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.processing_label.clone().or(d.prompt.label.clone());
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm
                    if label.as_ref() == Some(&LINK_GATE) =>
                {
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { min, .. }
                    if label.as_ref() == Some(&LINK_CARD_PICK) =>
                {
                    assert_eq!(min, 0, "the link is optional after the cost");
                    declined = true;
                    e.answer_choice(Answer::Indices(vec![]))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert!(declined);
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10, "no link cost was paid");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the Tamer stays suspended"
        );
        assert!(
            c.players[0].battle.iter().find(|i| i.iid == 3).is_some_and(
                |i| i.stack().to_vec() == vec!["T-LINK".to_string(), "T-FILL".to_string()]
            ),
            "the digivolution card stayed put"
        );
    }
}
