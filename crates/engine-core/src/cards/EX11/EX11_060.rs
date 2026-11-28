//! EX11-060 Arisa Kinosaki（城之崎有紗） — Tamer / Yellow / play cost 4 / [LIBERATOR].
//! [Effect]
//!   [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!   [All Turns] When any of your Tokens or [Puppet] trait Digimon are deleted, by suspending this
//!     Tamer, ＜Draw 1＞. If deleted by ＜Overclock＞, you may play 1 level 4 or lower [Puppet] trait
//!     Digimon card from your hand without paying the cost.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A:
//!   Q5914 — the "if deleted by ＜Overclock＞" condition is met ONLY when THIS box was triggered by a
//!     Token/Digimon being deleted BY ＜Overclock＞ (the §16-34 sacrifice, or an attack using
//!     ＜Overclock＞ that deletes). It is NOT met when the deletion was by any OTHER method, nor a
//!     battle deletion.
//!
//! References: §15-7-2.

use crate::card_query::catalog::ex11_060 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_060::SUSPEND_GATE;

/// "[Puppet] trait" — exact trait match (a printed archetype token).
fn has_puppet(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex11_060::TRAIT_EXACT_PUPPET.matches(&d)
}

/// The ＜Overclock＞ rider's free-play candidate: a ≤Lv4 [Puppet]-trait Digimon card.
fn puppet_digimon_le_lv4(d: LiveCard<'_>) -> bool {
    d.is_digimon_card() && has_puppet(d) && d.is_level_at_most(4)
}

/// effect[0] `[Start of Your Turn]`: if you have 2 or less memory, set it to 3.
fn start_of_turn_set_three(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

/// effect[1] `[All Turns]`: when your Tokens/[Puppet] Digimon are deleted, by suspending this Tamer,
/// ＜Draw 1＞. If deleted by ＜Overclock＞, you may then free-play a ≤Lv4 [Puppet] Digimon from hand.
const ON_TOKEN_OR_PUPPET_DELETED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        let matched: Vec<_> = ctx
            .event
            .deletions()
            .iter()
            .filter(|m| {
                m.owner == ctx.controller
                    && (ctx.registry.get(&m.top).is_some_and(|d| d.is_token())
                        || m.facts.as_ref().is_some_and(|f| {
                            f.is_digimon && f.matches_trait(&query::TRAIT_EXACT_PUPPET)
                        }))
            })
            .collect();
        if matched.is_empty() {
            return false;
        }

        // §15-7-2 "by suspending this Tamer" (fail-closed on already-suspended / can't-suspend).
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) || false {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let matched: Vec<_> = ctx
                .event
                .deletions()
                .iter()
                .filter(|m| {
                    m.owner == ctx.controller
                        && (ctx.registry.get(&m.top).is_some_and(|d| d.is_token())
                            || m.facts.as_ref().is_some_and(|f| {
                                f.is_digimon && f.matches_trait(&query::TRAIT_EXACT_PUPPET)
                            }))
                })
                .collect();
            let by_overclock = matched.iter().any(|m| m.cause == Cause::Overclock);

            Ok(Outcome::then_sequence(
                vec![Op::Draw {
                    player: ctx.controller,
                    n: 1,
                }],
                move |ctx, _| {
                    let ops = Vec::new();
                    // "If deleted by ＜Overclock＞, you may play 1 level 4 or lower [Puppet] Digimon card
                    // from your hand without paying the cost" (Q5914). `Cause::Overclock` labels ONLY the
                    // §16-34 ＜Overclock＞ deletion, so this rider fires exactly then.
                    if by_overclock {
                        return crate::cards::common::play_one_card_from_zones_step(
                            ctx,
                            &[Zone::Hand],
                            puppet_digimon_le_lv4,
                        );
                    }
                    Ok(ops_or_nothing(ops))
                },
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX11-060",
    name: "城之崎有紗",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::LIBERATOR],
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
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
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
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 or less memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】若内存值不多于2，则将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When any of your Tokens or [Puppet] trait Digimon are deleted, by suspending this Tamer, ＜Draw 1＞. If deleted by ＜Overclock＞, you may play 1 level 4 or lower [Puppet] trait Digimon card from your hand without paying the cost.",
                "【お互いのターン】自分のトークンか特徴に「パペット型」を持つ自分のデジモンが消滅したとき、このテイマーをレストさせることで、≪1ドロー≫。≪オーバークロック≫で消滅していたなら、自分の手札から、特徴に「パペット型」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】我方的指示物或我方擁有「玩偶型」特徵的數碼寶貝消滅時，使此馴獸師休息，《1抽》。若因《超頻》消滅時，從我方手牌中，1張擁有「玩偶型」特徵v.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合】当我方的替代卡或我方拥有“玩偶型”特征的数码宝贝被消灭时，可将此驯兽师转换为休息状态，并《抽1张卡》。若是通过《超频》效果被消灭，则可以从我方的手牌中，不支付费用登场1张拥有“玩偶型”特征且等级不高于Lv.4的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn_set_three(ctx),
            },
        ),
        Effect::staged(
            When::OnAnyDeletion,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_TOKEN_OR_PUPPET_DELETED_STAGES,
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

    fn deleted_facts(
        game: &Game,
        registry: &Registry,
        owner: Pid,
        iid: crate::Iid,
        top: &str,
    ) -> Option<crate::state::CardAtEvent> {
        let mut before = game.clone();
        for player in &mut before.players {
            player.battle.retain(|i| i.iid != iid);
        }
        before.players[owner]
            .battle
            .push(Instance::new(iid, vec![top.into()]));
        Some(
            crate::state::CardAtEvent::capture(&before, registry, iid).expect("deleted card facts"),
        )
    }

    static PUPPET: CardDef = CardDef {
        number: "T-PUP",
        name: "ピノッキモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A ＜Overclock ([Puppet])＞ Digimon: at end of turn it may delete a Token/other [Puppet] to attack
    // a player without suspending — the §16-34 sacrifice deletion the chain test drives.
    static OVERCLOCKER: CardDef = CardDef {
        number: "T-OCLK",
        name: "Overclockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::PUPPET],
        properties: &[Property::Overclock {
            trait_: "パペット型",
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // effect[0] [Start of Your Turn]: 2 memory ≤ 2 → set to 3.
    #[test]
    fn start_of_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 1;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-060"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(e.committed().memory, 3, "memory set to 3");
    }

    // effect[1] [All Turns]: a your [Puppet] Digimon is deleted → suspend Arisa → Draw 1.
    #[test]
    fn puppet_deletion_suspends_and_draws() {
        let reg = Registry::new(vec![&CARD, &PUPPET, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-060"], false));
        g.players[0].deck = vec!["T-OPP".into(); 3];
        let answers = [Answer::Optional(
            (true).then(|| Box::new(Answer::Bool(true))),
        )];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-060".into()),
            0,
            crate::LiveEvent::Deleted {
                members: vec![crate::DeletionData {
                    battle_opponent: None,
                    iid: 9,
                    top: "T-PUP".into(),
                    owner: 0,
                    cause: Cause::Effect,
                    had_digivolution: false,
                    digivolution_cards: Vec::new(),

                    facts: deleted_facts(&g, &reg, 0, 9, "T-PUP"),
                    by: None,
                }],
            },
            When::OnAnyDeletion,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match crate::OutcomeData::Sequence(flatten_paid(
            &ctx,
            CARD.effects[1].test_run(&ctx).expect("no pause"),
        )) {
            crate::OutcomeData::Sequence(ops) => {
                assert!(
                    ops.iter()
                        .any(|o| matches!(o, crate::OpData::Suspend { iid: 1 })),
                    "suspends Arisa, got {ops:?}"
                );
                assert!(
                    ops.iter()
                        .any(|o| matches!(o, crate::OpData::Draw { n: 1, .. })),
                    "Draw 1, got {ops:?}"
                );
            }
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // ＜Overclock＞ rider (Q5914): a [Puppet] deletion labeled `Cause::Overclock` offers a free play
    // of a ≤Lv4 [Puppet] Digimon from hand after the suspend/Draw.
    #[test]
    fn overclock_deletion_offers_free_puppet_play() {
        let reg = Registry::new(vec![&CARD, &PUPPET, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-060"], false));
        g.players[0].hand = vec!["T-PUP".into()]; // a ≤Lv4 [Puppet] Digimon to free-play
        g.players[0].deck = vec!["T-OPP".into(); 3];
        // yes to suspend gate, yes to the free-play gate, then pick the hand card (index 0).
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Bool(true)))),
            Answer::Indices(vec![0]),
        ];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-060".into()),
            0,
            crate::LiveEvent::Deleted {
                members: vec![crate::DeletionData {
                    battle_opponent: None,
                    iid: 9,
                    top: "T-PUP".into(),
                    owner: 0,
                    cause: Cause::Overclock,
                    had_digivolution: false,
                    digivolution_cards: Vec::new(),

                    facts: deleted_facts(&g, &reg, 0, 9, "T-PUP"),
                    by: None,
                }],
            },
            When::OnAnyDeletion,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match crate::OutcomeData::Sequence(flatten_paid(
            &ctx,
            CARD.effects[1].test_run(&ctx).expect("no pause"),
        )) {
            crate::OutcomeData::Sequence(ops) => {
                assert!(
                    ops.iter()
                        .any(|o| matches!(o, crate::OpData::Suspend { iid: 1 })),
                    "suspends Arisa"
                );
                assert!(
                    ops.iter()
                        .any(|o| matches!(o, crate::OpData::Draw { n: 1, .. })),
                    "Draw 1"
                );
                assert!(
                    ops.iter().any(|o| matches!(
                        o,
                        crate::OpData::PlayCardFromZone {
                            payment: Payment::WithoutPaying,
                            ..
                        }
                    )),
                    "the ＜Overclock＞ rider free-plays a [Puppet] from hand, got {ops:?}"
                );
            }
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // CHAIN-LEVEL (Q5914): drive a REAL ＜Overclock＞ end-of-turn sacrifice through the engine — the
    // §16-34 sacrifice is deleted with `Cause::Overclock` from `overclock_step`, so Arisa's rider
    // free-plays a hand [Puppet]. Revert-proof for the ENGINE side: if `overclock_step` reverts to
    // `Cause::Effect`, the rider stops firing and the hand [Puppet] is never played → this fails.
    #[test]
    fn real_overclock_sacrifice_triggers_arisa_free_play() {
        let reg = Registry::new(vec![&CARD, &PUPPET, &OVERCLOCKER, &OPP]);
        let mut g = Game::new();
        g.turn = 0; // p0's turn (Arisa's controller)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-060"], false)); // Arisa, unsuspended
        g.players[0].battle.push(inst(2, &["T-OCLK"], false)); // the ＜Overclock＞ Digimon
        g.players[0].battle.push(inst(3, &["T-PUP"], false)); // the [Puppet] sacrifice
        g.players[0].hand = vec!["T-PUP".into()]; // the ≤Lv4 [Puppet] Arisa can free-play
        g.players[0].deck = vec!["T-OPP".into(); 3];
        g.players[1].security = vec!["T-OPP".into()]; // something for the player-attack to check
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        // Pass ends p0's turn → §6-6 ＜Overclock＞ window. Answer generically: take the overclock offer
        // (sacrifice iid 3 → attack the player), then Arisa's suspend + free-play gates + the hand pick.
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    // Overclock sacrifice pick = the [Puppet] iid 3; else take the first option.
                    let pick = if options.contains(&3) { 3 } else { options[0] };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChooseCards { .. } => {
                    assert_eq!(
                        e.game().players[0].deck.len(),
                        2,
                        "Draw resolved before the free-play pick"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseMode { labels, .. } => {
                    // Prefer a non-decline mode (index ≥ 1) so the ＜Overclock＞ attack proceeds.
                    e.answer_choice(Answer::Number(if labels.len() > 1 { 1 } else { 0 }))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // The [Puppet] sacrifice (iid 3) is gone (deleted by ＜Overclock＞), and Arisa's rider free-played
        // the hand [Puppet] as a NEW field instance (iid ≥ next_iid 40). Arisa ALSO drew 1, so the hand
        // COUNT is unchanged (drew 1, played 1) — the played instance is the load-bearing proof.
        let _ = hand_before;
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 3),
            "the [Puppet] sacrifice was deleted by ＜Overclock＞"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid >= 40 && i.stack() == vec!["T-PUP".to_string()]),
            "Arisa's ＜Overclock＞ rider free-played the hand [Puppet] (only fires on Cause::Overclock)"
        );
    }

    // REVERT-PROOF: the SAME [Puppet] deletion labeled `Cause::Effect` does NOT offer the free play.
    #[test]
    fn non_overclock_deletion_no_free_play() {
        let reg = Registry::new(vec![&CARD, &PUPPET, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-060"], false));
        g.players[0].hand = vec!["T-PUP".into()];
        g.players[0].deck = vec!["T-OPP".into(); 3];
        let answers = [Answer::Optional(
            (true).then(|| Box::new(Answer::Bool(true))),
        )]; // only the suspend gate is asked
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-060".into()),
            0,
            crate::LiveEvent::Deleted {
                members: vec![crate::DeletionData {
                    battle_opponent: None,
                    iid: 9,
                    top: "T-PUP".into(),
                    owner: 0,
                    cause: Cause::Effect,
                    had_digivolution: false,
                    digivolution_cards: Vec::new(),

                    facts: deleted_facts(&g, &reg, 0, 9, "T-PUP"),
                    by: None,
                }],
            },
            When::OnAnyDeletion,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match crate::OutcomeData::Sequence(flatten_paid(
            &ctx,
            CARD.effects[1].test_run(&ctx).expect("no pause"),
        )) {
            crate::OutcomeData::Sequence(ops) => {
                assert!(
                    ops.iter()
                        .any(|o| matches!(o, crate::OpData::Suspend { iid: 1 })),
                    "still suspends"
                );
                assert!(
                    ops.iter()
                        .any(|o| matches!(o, crate::OpData::Draw { n: 1, .. })),
                    "still draws"
                );
                assert!(
                    !ops.iter()
                        .any(|o| matches!(o, crate::OpData::PlayCardFromZone { .. })),
                    "NO free play on a non-＜Overclock＞ deletion, got {ops:?}"
                );
            }
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // REVERT-PROOF: a non-token, non-[Puppet] deletion does NOT fire the box.
    #[test]
    fn non_puppet_deletion_does_nothing() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-060"], false));
        let no: [Answer; 0] = [];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-060".into()),
            0,
            crate::LiveEvent::Deleted {
                members: vec![crate::DeletionData {
                    battle_opponent: None,
                    iid: 9,
                    top: "T-PLAIN".into(),
                    owner: 0,
                    cause: Cause::Effect,
                    had_digivolution: false,
                    digivolution_cards: Vec::new(),

                    facts: deleted_facts(&g, &reg, 0, 9, "T-PLAIN"),
                    by: None,
                }],
            },
            When::OnAnyDeletion,
            None,
            None,
            None,
            &no,
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                CARD.effects[1].test_run(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "a non-token/non-[Puppet] deletion never fires"
        );
    }

    // An OPPONENT's [Puppet] deletion does NOT fire the box (owner-scoped).
    #[test]
    fn opponent_puppet_deletion_does_nothing() {
        let reg = Registry::new(vec![&CARD, &PUPPET]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-060"], false));
        let no: [Answer; 0] = [];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-060".into()),
            0,
            crate::LiveEvent::Deleted {
                members: vec![crate::DeletionData {
                    battle_opponent: None,
                    iid: 9,
                    top: "T-PUP".into(),
                    owner: 1, // the OPPONENT's [Puppet]
                    cause: Cause::Effect,
                    had_digivolution: false,
                    digivolution_cards: Vec::new(),

                    facts: deleted_facts(&g, &reg, 1, 9, "T-PUP"),
                    by: None,
                }],
            },
            When::OnAnyDeletion,
            None,
            None,
            None,
            &no,
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                CARD.effects[1].test_run(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "only YOUR Tokens/[Puppet] Digimon fire this box"
        );
    }

    // [Security]: a checked Arisa is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        g.players[1].battle.push(inst(1, &["T-OPP"], false));
        g.players[0].security = vec!["EX11-060".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX11-060")),
            "the Tamer played from security for free"
        );
    }
}
