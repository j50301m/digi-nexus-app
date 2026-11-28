//! EX5-065 Sayo & Koh（サヨ＆コウ） — Tamer / Blue / play cost 3 / [Night Claw].
//! [Effect]
//!   [Your Turn] When an effect places the top card of one of your Digimon in a Digimon's digivolution
//!     cards, by suspending this Tamer, gain 1 memory.
//!   [Start of Opponent's Turn] By playing 1 card with the same level as one of your [Night Claw] or
//!     [Light Fang] trait Digimon from that Digimon's digivolution cards without paying the cost, 2 of
//!     your Digimon may DNA digivolve into a Digimon card in your hand. At the end of the turn, return
//!     the Digimon played by this effect to the hand.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A:
//!   Q3669: box0 fires on the "place the top card of one of your Digimon as a digivolution card"
//!     placement (a ＜CS-cycle＞ / an into-another-Digimon top placement) — NOT when a card becomes a
//!     digivolution card through DIGIVOLUTION.
//!   Q3670: [On Play] triggers, but cannot activate if the played Digimon becomes a DNA source
//!     before activation. The current effect finishes before pending triggers resolve.
//!     https://digimoncard.com/rule/?card_no=EX5-065
//!
//! - effect[0] `[Your Turn]` observes an own Digimon's actual top-card placement into its
//!   own or another own Digimon's digivolution cards (Q3669), then may suspend to gain 1 memory.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_065::BOX1_GATE;
use crate::decision::prompt::catalog::ex5_065::DNA_SET_PROMPT;
use crate::decision::prompt::catalog::ex5_065::SUSPEND_GATE;
use crate::decision::prompt::catalog::ex5_065::UNDER_PICK;

/// A field Digimon whose TOP has the [Night Claw] or [Light Fang] trait (the archetype gate, read
/// like the single `Filter::has_trait` — effective traits of the printed top).
fn is_archetype_host(ctx: &Ctx, iid: Iid) -> bool {
    top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| {
        crate::card_query::catalog::ex5_065::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex5_065::TRAIT_EXACT_2.matches(&d)
    })
}

/// The stack positions under `host`'s top that are same-level Digimon under-cards — the §15-7 cost's
/// own candidates. Whether a DNA target exists belongs to the post-condition (§15-7-5).
fn playable_under_positions(ctx: &Ctx, host: Iid) -> Vec<usize> {
    let Some(inst) = ctx.game.instance(&host) else {
        return Vec::new();
    };
    let host_level = top_card_def(ctx.game, ctx.registry, host)
        .map_or(CardNumber::ABSENT, |d| d.effective_level());
    if !host_level.exists() {
        return Vec::new();
    }
    inst.under_cards(ctx.registry)
        .filter(|(_, d)| {
            d.printed_card_type() == CardType::Digimon && d.printed_level().equal_to(host_level)
        })
        .map(|(pos, _)| pos)
        .collect()
}

/// The [Night Claw]/[Light Fang] hosts the cost can be paid on (a same-level Digimon under-card to
/// play).
fn hosts_with_payable_cost(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|h| {
            is_archetype_host(ctx, h.clone())
                && !playable_under_positions(ctx, h.clone()).is_empty()
        })
        .collect()
}

/// `[Start of Opponent's Turn]`: for free, play a same-level under-card of a [Night Claw]/[Light Fang]
/// Digimon, then DNA digivolve 2 of your Digimon into a DNA-capable hand card; the played
/// Digimon returns to the hand at the end of this opponent turn.
static PLAY_DNA_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.game.turn() != ctx.controller,
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&BOX1_GATE),
        payment: CostPlan::One(CostPart::PlayUnderDigimonFree {
            candidates: |ctx| {
                hosts_with_payable_cost(ctx)
                    .into_iter()
                    .flat_map(|host| {
                        playable_under_positions(ctx, host.clone())
                            .into_iter()
                            .map(move |position| (host.clone(), position))
                    })
                    .collect()
            },
            prompt: &UNDER_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, input| {
            let Some(played) = input
                .paid()
                .and_then(|paid| paid.applied().played().first().cloned())
            else {
                return Ok(Outcome::Nothing);
            };
            schedule_and_dna(ctx, played)
        }),
    }),
};

/// The return is independent of whether DNA is declined, unavailable, or fails during Would.
fn schedule_and_dna(ctx: &Ctx, played: Iid) -> RunResult {
    let mut ops = vec![Op::ScheduleFutureLeave {
        repeat: false,
        iid: played,
        when_turn_count: ctx.game.turn_count(),
        kind: FutureLeaveKind::ReturnTopToHand,
        at: FutureLeaveAt::OpponentTurnEnd,
    }];
    let candidates: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, card)| {
            ctx.registry
                .get(card)
                .is_some_and(|d| d.printed_card_type() == CardType::Digimon && !d.dna().is_empty())
        })
        .map(|(index, card)| (index, card.clone()))
        .collect();

    let set_ok = |t: usize, a: &DnaSourceCand, b: &DnaSourceCand| {
        let (DnaSourceCand::Field(a), DnaSourceCand::Field(b)) = (a, b) else {
            return false;
        };
        candidates.get(t).is_some_and(|&(hand_idx, _)| {
            ctx.effect_dna_from_hand_available(hand_idx, [a.clone(), b.clone()])
        })
    };
    // The card says "2 of your Digimon", so the played Digimon need not be a DNA source.
    let Some((hand_idx, sources)) = ctx.pick_dna_field_set_prompt(
        DnaTargetSlot {
            zone: CardZone::Hand,
            candidates: candidates.clone(),
        },
        DnaSourceSlots::optional_pool(ctx.all_digimons(Filter::your_digimon())),
        Some(&set_ok),
        &DNA_SET_PROMPT,
    )?
    else {
        return Ok(Outcome::Sequence(ops));
    };
    ops.push(Op::DnaDigivolve {
        hand_idx,
        sources,
        then: None,
    });
    Ok(Outcome::Sequence(ops))
}

/// `[Your Turn]` (`When::AnyUnderPlaced`): when an effect ＜CS-cycle＞s the top card of one of your
/// Digimon into its digivolution cards, by suspending this Tamer, gain 1 memory.
const YOUR_TURN_CYCLE_SUSPEND_GAIN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Event::UnderPlaced { origin, .. } = &ctx.event else {
            return false;
        };
        // Q3669: the actual field top may enter this or another own Digimon's stack.
        if !origin.moved_digimon_top_owned_by(ctx.controller) {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // "by suspending this Tamer" — payable only when this Tamer is unsuspended.
        if ctx.game.instance(&me).is_none_or(|i| i.suspended()) {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX5-065",
    name: "サヨ＆コウ",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::NIGHT_CLAW],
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
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Opponent's Turn]",
                "【相手のターン開始時】",
                "【對方回合開始時】",
                "【对方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Opponent's Turn] By playing 1 card with the same level as one of your [Night Claw] or [Light Fang] trait Digimon from that Digimon's digivolution cards without paying the cost, 2 of your Digimon may DNA digivolve into a Digimon card in your hand. At the end of the turn, return the Digimon played by this effect to the hand.",
                "【相手のターン開始時】特徴に「ナイトクロウ」/「ライトファング」を持つ自分のデジモンの進化元から、そのデジモンと同じLv.のカード1枚をコストを支払わずに登場させることで、自分のデジモン2体で手札のデジモンカードにジョグレス進化できる。この効果で登場したデジモンはターン終了時に手札に戻る。",
                "【對方回合開始時】從我方擁有「夜之爪」/「光之牙」特徵的數碼寶貝的進化元中，使1張與該數碼寶貝相同Lv.的卡片不需耗費消耗值登場，可以將我方2隻數碼寶貝合體進化成手牌中的數碼寶貝卡。以此效果登場的數碼寶貝在回合結束時放回手牌。",
                "【对方的回合开始时】可从我方拥有“夜之爪”/“光之牙”特征的数码宝贝进化源中，不支付费用登场1张与该数码宝贝Lv.相同的卡牌，并可以将我方的2只数码宝贝合步进化成手牌中的数码宝贝卡牌。通过此效果登场的数码宝贝在回合结束时放回到手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When an effect places the top card of one of your Digimon in a Digimon's digivolution cards, by suspending this Tamer, gain 1 memory.",
                "【自分のターン】自分のデジモンに重ねられているカードが効果でデジモンの進化元に置かれたとき、このテイマーをレストさせることで、メモリー+1。",
                "【我方回合】疊放在我方數碼寶貝的卡片因效果而被放置在數碼寶貝的進化元時，使此馴獸師休息，記憶體+1。",
                "【我方的回合】当重叠在我方数码宝贝上的卡牌因效果被置于数码宝贝进化源中时，可将此驯兽师转换为休息状态，并使内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::AnyUnderPlaced,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &YOUR_TURN_CYCLE_SUSPEND_GAIN_STAGES,
            },
        ),
        Effect::staged(
            When::StartOfOpponentTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLAY_DNA_STAGES,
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

    // A Digimon that ＜CS-cycle＞s host iid 2 when its [Main] is activated (mirrors the EX5-001 PLACER).
    static PLACER: CardDef = CardDef {
        number: "T-PLC",
        name: "Placermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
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
                        crate::OpData::PlaceOwnTopStackAsBottomDigivolution {
                            iid: ctx.game.test_reference(2),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static TOPMON: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static UNDERMON: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // box1 fixtures: a [Night Claw] Lv.4 host (T-HOST) over a same-level Lv.4 under-card (T-UNDER);
    // a Red Lv.4 second material (T-OTHER); a Lv.5 DNA card (T-DNA) fusing Blue Lv.4 + Red Lv.4.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::NIGHT_CLAW],
        ..CardDef::EMPTY
    };
    static ON_PLAY_GATE: PromptRef =
        PromptRef::new("Gain 1 memory?", "メモリー+1？", "記憶體+1？", "内存值+1？");
    static UNDER: CardDef = CardDef {
        number: "T-UNDER",
        name: "Undercardmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    if !ctx.activation_gate(&ON_PLAY_GATE)? {
                        return Ok(crate::OutcomeData::Nothing);
                    }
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
    static OTHER: CardDef = CardDef {
        number: "T-OTHER",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static DNA: CardDef = CardDef {
        number: "T-DNA",
        name: "Dnamon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(4),
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };

    static PLAY_OBSERVER: CardDef = CardDef {
        number: "T-WATCH",
        name: "Play observer",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::WhenPlayedByEffect,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 2,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static DNA_BLOCKER: CardDef = CardDef {
        number: "T-BLOCK",
        name: "Would DNA blocker",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::WouldDigivolve,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let crate::LiveEvent::WouldDigivolve {
                        ref sources,
                        dna: true,
                        ..
                    } = ctx.event.clone()
                    else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    Ok(crate::OutcomeData::Sequence(
                        sources
                            .iter()
                            .map(|iid| crate::OpData::Restrict {
                                iid: iid.clone(),
                                restriction: Restriction::Digivolve,
                                duration: crate::DurationData::ThisTurn,
                            })
                            .collect(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static RED_AURA: CardDef = CardDef {
        number: "T-AURA",
        name: "Red aura",
        card_type: CardType::Tamer,
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourAll,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::AddColor(Color::Red)]),
        }],
        ..CardDef::EMPTY
    };
    static RED_DNA: CardDef = CardDef {
        number: "T-RED-DNA",
        name: "Red DNA",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(4),
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Your Turn]: an effect ＜CS-cycle＞s one of your Digimon (host iid 2) → Sayo & Koh may suspend to
    // gain 1 memory. Revert-proof: declining the gate suspends nothing and gains nothing.
    #[test]
    fn your_turn_cycle_suspends_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &PLACER, &TOPMON, &UNDERMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-065"], false)); // Sayo & Koh (unsuspended)
        g.players[0]
            .battle
            .push(inst(2, &["T-UND", "T-TOP"], false)); // the Digimon that will cycle
        g.players[0].battle.push(inst(3, &["T-PLC"], false)); // the cycler
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // accept the suspend gate
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Sayo & Koh suspended"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            1,
            "gained 1 memory from the ＜CS-cycle＞"
        );
    }

    // Declining the suspend gate → no suspend, no memory.
    #[test]
    fn your_turn_cycle_declined_does_nothing() {
        let reg = Registry::new(vec![&CARD, &PLACER, &TOPMON, &UNDERMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-065"], false));
        g.players[0]
            .battle
            .push(inst(2, &["T-UND", "T-TOP"], false));
        g.players[0].battle.push(inst(3, &["T-PLC"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "not suspended on decline"
        );
        assert_eq!(crate::memory_from(c, 0), 0, "no memory on decline");
    }

    // [Security]: a checked Sayo & Koh enters the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &TOPMON]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        g.players[1].battle.push(inst(1, &["T-TOP"], false)); // attacker
        g.players[0].security = vec!["EX5-065".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["EX5-065".to_string()]),
            "Sayo & Koh entered the field as a Tamer from security"
        );
    }

    // Blocked step 1: the §15-1-3 turn flag stops the play-from-under, so the same-level
    // card stays a digivolution card. "The Digimon played by this effect" is then nobody: no DNA
    // window is opened and no end-of-turn return is scheduled. The old forecast used `next_iid` for
    // both, so a blocked play offered a phantom DNA material and scheduled a stranger's return.
    #[test]
    fn a_blocked_play_from_under_opens_no_dna_window() {
        let reg = Registry::new(vec![&CARD, &HOST, &UNDER, &OTHER, &DNA]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Unsuspend;
        g.turn_count = 7;
        g.memory = -3;
        g.next_iid = 50;
        g.cant_play_digimon_by_effect = Some(0); // §15-1-3: this play can't happen
        g.players[0].battle.push(inst(1, &["EX5-065"], false));
        g.players[0]
            .battle
            .push(inst(2, &["T-UNDER", "T-HOST"], false));
        g.players[0].battle.push(inst(3, &["T-OTHER"], false));
        g.players[0].hand = vec!["T-DNA".into()];
        g.players[0].deck = vec!["T-OTHER".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        let mut saw_dna_window = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision while paused")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![options.first().copied().unwrap_or(0)]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => {
                    saw_dna_window = true;
                    e.answer_choice(dna_grouped_answer(
                        &options,
                        &groups,
                        "T-DNA",
                        &["T-UNDER", "T-OTHER"],
                    ))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            !saw_dna_window,
            "no play, no material — the DNA window must not be opened"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.stack() == vec!["T-UNDER".to_string(), "T-HOST".to_string()]),
            "the play lock held: T-UNDER stayed a digivolution card"
        );
        assert!(
            c.pending_future_leaves.is_empty(),
            "nothing was played, so no end-of-turn return is scheduled: {:?}",
            c.pending_future_leaves
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-DNA"),
            "the DNA target stayed in hand"
        );
    }

    // box1 [Start of Opponent's Turn]: on p1's turn-start (Unsuspend), p0's Sayo & Koh plays T-HOST's
    // same-level under-card (T-UNDER) for free (allocated iid 50), schedules its end-of-turn return,
    // and DNA-digivolves it + T-OTHER into the hand card T-DNA. Revert-proof: remove box1 → the
    // OpponentTurnStarted trigger has no listener, so nothing is played/scheduled/DNA'd.
    #[test]
    fn box1_start_of_opponent_turn_plays_and_dna_digivolves() {
        let reg = Registry::new(vec![&CARD, &HOST, &UNDER, &OTHER, &DNA]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn → p0 (Sayo & Koh's owner) is the NON-turn player
        g.phase = Phase::Unsuspend; // AdvancePhase fires StartOfOpponentTurn for p0
        g.turn_count = 7;
        g.memory = -3; // p1-signed (p1's turn is live)
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX5-065"], false)); // Sayo & Koh (Tamer)
        g.players[0]
            .battle
            .push(inst(2, &["T-UNDER", "T-HOST"], false)); // [Night Claw] host + same-level under-card
        g.players[0].battle.push(inst(3, &["T-OTHER"], false)); // the second DNA material (Red Lv.4)
        g.players[0].hand = vec!["T-DNA".into()]; // the DNA target
        g.players[0].deck = vec!["T-OTHER".into(); 3]; // §8-2-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        let mut saw_gate = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("decision while paused");
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true)) // accept the box1 gate
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![options.first().copied().unwrap_or(0)]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // The one DNA window: T-DNA target + the played T-UNDER (played) + T-OTHER.
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "T-DNA",
                    &["T-UNDER", "T-OTHER"],
                )),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            saw_gate,
            "the box1 [Start of Opponent's Turn] gate was offered"
        );
        let c = e.committed();
        // The under-card was played out of the host (host now only holds its top).
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.stack() == vec!["T-HOST".to_string()]),
            "T-UNDER was played out of the host (allocated iid 50)"
        );
        // The DNA hand card is now a field DNA Digimon fusing both sources (T-UNDER + T-OTHER under T-DNA).
        let dna_result = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-DNA"));
        assert!(
            dna_result.is_some_and(|i| i.stack().len() == 3
                && i.stack().iter().any(|s| s == "T-UNDER")
                && i.stack().iter().any(|s| s == "T-OTHER")),
            "T-DNA is on top of a merged 2-source stack (DNA digivolve)"
        );
        // The second source (iid 3) was consumed into the merged DNA instance.
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 3),
            "the second DNA material (iid 3) was consumed"
        );
        // The engine emitted a DNA digivolve (ClientEvent::Digivolved with no single `from` source).
        assert!(
            e.events().iter().any(|ev| matches!(
                ev,
                ClientEvent::Digivolved { card, from: None } if card.card.as_deref() == Some("T-DNA")
            )),
            "Event::Digivolved (dna: true → ClientEvent from: None) for T-DNA"
        );
        // The end-of-turn return of the played Digimon (allocated iid 50) is scheduled.
        assert!(
            c.pending_future_leaves
                .iter()
                .any(|fl| fl.iid == 50 && fl.kind == FutureLeaveKind::ReturnTopToHand),
            "the played Digimon's end-of-opponent-turn return-to-hand is scheduled"
        );
    }

    // §15-7-5: an empty hand (no DNA target) does not hide the gate — the cost is payable, so the
    // offer stands, the under-card is played for free, and 裁決 61 still schedules its end-of-turn
    // return even though the DNA digivolution never happens.
    #[test]
    fn the_gate_is_offered_with_no_dna_target_in_hand() {
        let reg = Registry::new(vec![&CARD, &HOST, &UNDER, &OTHER, &DNA]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn → p0 is the NON-turn player
        g.phase = Phase::Unsuspend;
        g.turn_count = 7;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX5-065"], false));
        g.players[0]
            .battle
            .push(inst(2, &["T-UNDER", "T-HOST"], false));
        g.players[0].battle.push(inst(3, &["T-OTHER"], false));
        g.players[0].hand = Vec::new(); // no DNA-capable card to digivolve into
        g.players[0].deck = vec!["T-OTHER".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        let mut saw_gate = false;
        let mut saw_dna_window = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("decision while paused").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&BOX1_GATE)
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
                        == Some(&BOX1_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![options.first().copied().unwrap_or(0)]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseGrouped { .. } => {
                    saw_dna_window = true;
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the gate was offered with no DNA target in hand");
        assert!(!saw_dna_window, "no DNA target — no DNA window");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.stack() == vec!["T-HOST".to_string()]),
            "the cost really was paid: T-UNDER left the host"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-UNDER")),
            "the under-card entered the field as its own Digimon"
        );
        assert!(
            c.pending_future_leaves
                .iter()
                .any(|fl| fl.iid == 50 && fl.kind == FutureLeaveKind::ReturnTopToHand),
            "裁決 61: the end-of-turn return is scheduled even with no DNA: {:?}",
            c.pending_future_leaves
        );
    }

    fn on_play_board() -> Game {
        let mut game = Game::new();
        game.turn = 1;
        game.phase = Phase::Unsuspend;
        game.turn_count = 7;
        game.memory = -5;
        game.next_iid = 50;
        let mut host = inst(2, &["T-UNDER", "T-HOST"], false);
        // Only the played Digimon can fill the Blue slot unless a test unlocks the host.
        host.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Digivolve),
            crate::DurationData::ThisTurn,
        ));
        game.players[0].battle = vec![
            inst(1, &["EX5-065"], false),
            host,
            inst(3, &["T-OTHER"], false),
            inst(4, &["T-WATCH"], false),
        ];
        game.players[0].hand = vec!["T-DNA".into()];
        game.players[0].deck = vec!["T-OTHER".into(); 5];
        game.players[1].deck = vec!["T-OTHER".into(); 5];
        game
    }

    fn resolve_on_play_start(e: &mut Engine, target: &str, sources: &[&str]) -> usize {
        let mut result = e.act(Action::AdvancePhase);
        let mut dna_windows = 0;
        for _ in 0..20 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let decision = e.decision().expect("paused decision").clone();
            let answer = match decision.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if decision
                        .prompt
                        .processing_label
                        .as_ref()
                        .or(decision.prompt.label.as_ref())
                        == Some(&ON_PLAY_GATE)
                    {
                        assert!(
                            e.game().pending_future_leaves.iter().any(|fl| fl.iid == 50),
                            "the entire Tamer frame, including the return schedule, finishes before On Play"
                        );
                    }
                    Answer::Bool(true)
                }
                DecisionKind::ChooseDigimon { options, .. } => Answer::Iids(vec![options[0]]),
                DecisionKind::ChooseCards { .. } => Answer::Indices(vec![0]),
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => {
                    assert_eq!(decision.prompt.label.as_ref(), Some(DNA_SET_PROMPT.text()));
                    dna_windows += 1;
                    let board = e.game();
                    assert_eq!(
                        board.memory, -5,
                        "neither On Play nor the observer may interrupt DNA"
                    );
                    assert!(board.players[0].battle.iter().any(|i| i.iid == 50));
                    let pending: Vec<_> = serde_json::to_value(board).unwrap()["pending"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .cloned()
                        .map(crate::state::test_pending_from_save)
                        .collect();
                    assert!(
                        pending.iter().any(|pe| pe.iid == Some(50)
                            && pe.source == "T-UNDER"
                            && matches!(&pe.event, crate::LiveEvent::Played { play } if play.iid == 50 && play.by_effect)),
                        "the real On Play must already be pending before DNA is chosen"
                    );
                    assert!(
                        pending.iter().any(|pe| pe.iid == Some(4)
                            && pe.event.effect_plays().any(|play| play.iid == 50)),
                        "the separate play observer is pending too"
                    );
                    if sources.is_empty() {
                        Answer::Indices(vec![])
                    } else {
                        let answer = dna_grouped_answer(&options, &groups, target, sources);
                        let Answer::Indices(indices) = &answer else {
                            unreachable!()
                        };
                        assert_eq!(indices.len(), 3);
                        let paused = e.game().clone();
                        assert_eq!(
                            e.answer_choice(Answer::Indices(indices[..2].to_vec())),
                            StepResult::AwaitDecision,
                            "a target and only one material cannot confirm a pooled DNA choice"
                        );
                        assert!(e.game().board_equals(&paused));
                        answer
                    }
                }
                DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected),
                other => panic!("unexpected decision: {other:?}"),
            };
            result = e.answer_choice(answer);
        }
        assert_eq!(
            result,
            StepResult::Idle,
            "the whole start-of-turn frame must finish"
        );
        dna_windows
    }

    fn assert_on_play_and_return(e: &Engine, source_survived: bool) {
        let game = e.committed();
        assert_eq!(
            game.memory,
            if source_survived { -2 } else { -3 },
            "the observer always gains 2; the surviving played source alone gains 1"
        );
        let activations = |iid| {
            e.events()
                .iter()
                .filter(|ev| {
                    matches!(ev,
            ClientEvent::EffectActivated { source, .. } if source.iid == Some(iid))
                })
                .count()
        };
        assert_eq!(activations(50), usize::from(source_survived));
        assert_eq!(
            activations(4),
            1,
            "consuming the played source must not cancel its observer"
        );
        assert_eq!(
            serde_json::to_value(game).unwrap()["pending"],
            serde_json::json!([])
        );
        let scheduled = game
            .pending_future_leaves
            .iter()
            .find(|fl| fl.iid == 50)
            .expect("the actual played source has an independent return schedule");
        assert_eq!(scheduled.controller, 0);
        assert_eq!(scheduled.when_turn_count, 7);
        assert_eq!(scheduled.kind, FutureLeaveKind::ReturnTopToHand);
        assert_eq!(scheduled.at, FutureLeaveAt::OpponentTurnEnd);
        assert_eq!(
            game.players[0].battle.iter().any(|i| i.iid == 50),
            source_survived
        );

        // A different future deletion must remain independent of this turn's return.
        let mut end = game.clone();
        end.phase = Phase::Main;
        end.pending_future_leaves.push(crate::FutureLeave {
            repeat: false,
            controller: 0,
            when_turn_count: 9,
            by: None,
            iid: 4,
            kind: FutureLeaveKind::Delete,
            at: FutureLeaveAt::OpponentTurnEnd,
        });
        let mut end = Engine::new(end, e.registry());
        assert_eq!(end.act(Action::Pass), StepResult::Idle);
        let after = end.committed();
        assert!(!after.players[0].battle.iter().any(|i| i.iid == 50));
        assert_eq!(
            after.players[0]
                .hand
                .iter()
                .filter(|c| *c == "T-UNDER")
                .count(),
            usize::from(source_survived),
            "return only the surviving original instance"
        );
        assert_eq!(after.pending_future_leaves.len(), 1);
        assert_eq!(after.pending_future_leaves[0].iid, 4);
        assert_eq!(after.pending_future_leaves[0].kind, FutureLeaveKind::Delete);
        assert!(after.players[0].battle.iter().any(|i| i.iid == 4));
        for instance in game.players[0].battle.iter().filter(|i| i.iid != 50) {
            assert!(
                after.players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == instance.iid),
                "the played source's return must not follow a DNA result or another instance"
            );
        }
    }

    #[test]
    fn on_play_waits_for_dna_and_only_a_consumed_source_loses_activation() {
        let reg = Registry::new(vec![
            &CARD,
            &HOST,
            &UNDER,
            &OTHER,
            &DNA,
            &PLAY_OBSERVER,
            &DNA_BLOCKER,
        ]);
        for (accept, blocked, use_played) in [
            (true, false, true),
            (false, false, true),
            (true, true, true),
            (true, false, false),
        ] {
            let mut game = on_play_board();
            if blocked {
                game.players[0].battle.push(inst(5, &["T-BLOCK"], false));
            }
            if !use_played {
                game.players[0].battle[1].buffs_mut().clear();
            }
            let mut e = Engine::new(game, &reg);
            let materials: &[&str] = if !accept {
                &[]
            } else if use_played {
                &["T-UNDER", "T-OTHER"]
            } else {
                &["T-HOST", "T-OTHER"]
            };
            assert_eq!(resolve_on_play_start(&mut e, "T-DNA", materials), 1);
            let succeeded = accept && !blocked;
            assert_eq!(e.events().iter().any(|ev| matches!(ev,
                ClientEvent::Digivolved { card, from: None } if card.card.as_deref() == Some("T-DNA"))), succeeded);
            assert_eq!(
                e.committed().players[0].hand.iter().any(|c| c == "T-DNA"),
                !succeeded
            );
            if blocked {
                assert!(
                    e.events().iter().any(|ev| matches!(ev,
                    ClientEvent::EffectActivated { source, .. } if source.iid == Some(5))),
                    "DNA must actually reach the Would interruption before failing"
                );
                assert!(crate::restriction_active(
                    e.committed(),
                    &reg,
                    50,
                    Restriction::Digivolve
                ));
            }
            assert_on_play_and_return(&e, !succeeded || !use_played);
        }
    }

    #[test]
    fn on_play_and_return_survive_no_hand_target_or_no_legal_pair() {
        let reg = Registry::new(vec![&CARD, &HOST, &UNDER, &OTHER, &DNA, &PLAY_OBSERVER]);
        for no_target in [true, false] {
            let mut game = on_play_board();
            if no_target {
                game.players[0].hand.clear();
            } else {
                game.players[0].battle[2].buffs_mut().push(Buff::rule(
                    BuffKind::Restrict(Restriction::Digivolve),
                    crate::DurationData::ThisTurn,
                ));
            }
            let mut e = Engine::new(game, &reg);
            assert_eq!(
                resolve_on_play_start(&mut e, "T-DNA", &[]),
                0,
                "a DNA requirement match alone must not offer a locked field pair"
            );
            assert_on_play_and_return(&e, true);
        }
    }

    #[test]
    fn dna_pair_reads_the_played_sources_persistent_colour() {
        let reg = Registry::new(vec![
            &CARD,
            &HOST,
            &UNDER,
            &OTHER,
            &DNA,
            &PLAY_OBSERVER,
            &RED_DNA,
            &RED_AURA,
        ]);
        for aura in [false, true] {
            let mut game = on_play_board();
            game.players[0].hand = vec!["T-RED-DNA".into()];
            if aura {
                game.players[0].battle.push(inst(5, &["T-AURA"], false));
            }
            let mut e = Engine::new(game, &reg);
            assert_eq!(
                resolve_on_play_start(&mut e, "T-RED-DNA", &["T-UNDER", "T-OTHER"]),
                usize::from(aura)
            );
            assert_eq!(
                e.committed().players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().is_some_and(|c| c == "T-RED-DNA")),
                aura
            );
            assert_on_play_and_return(&e, !aura);
        }
    }
}

#[cfg(test)]
mod source_position_regressions {
    use super::*;

    #[test]
    fn another_digimons_top_placement_also_triggers_sayo_and_koh() {
        let registry = Registry::new(crate::cards::all_cards());
        let mut game = Game::new();
        game.turn = 0;
        game.phase = Phase::Main;
        game.turn_count = 4;
        game.memory = 10;
        game.next_iid = 20;
        game.players[0]
            .battle
            .push(Instance::new(1, vec!["EX5-065".into()]));
        game.players[0]
            .battle
            .push(Instance::new(2, vec!["BT17-056".into()]));
        game.players[0].hand = vec!["ST13-02".into()];
        game.players[0].deck = vec!["ST1-03".into(); 10];
        let mut engine = Engine::new(game, &registry);
        let mut result = engine.act(Action::PlayFromHand { player: 0, idx: 0 });
        for _ in 0..30 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let answer = match engine.decision().expect("decision").kind.selection_kind() {
                DecisionKind::ChooseDigimon { .. } => Answer::Iids(vec![2]),
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                other => panic!("unexpected decision: {other:?}"),
            };
            result = engine.answer_choice(answer);
        }
        assert_eq!(result, StepResult::Idle);
        let state = engine.committed();
        assert!(
            state.players[0]
                .battle
                .iter()
                .find(|card| card.iid == 1)
                .expect("tamer")
                .suspended
        );
        assert_eq!(
            state.memory, 8,
            "pay 3 for Zubamon, gain 1 for the field-top placement"
        );
        assert_eq!(
            state.players[0]
                .battle
                .iter()
                .find(|card| card.iid == 2)
                .expect("host")
                .stack()
                .len(),
            2
        );
    }
}
