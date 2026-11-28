//! BT22-095 Akemi Suedou（末堂アケミ） — Tamer / White / play 4 / [CS].
//! [Effect]
//!   [Security] Play this card without paying the cost.
//!   [Your Turn] When any of your Digimon with the [Eater] trait are played, by suspending this Tamer,
//!     gain 1 memory. Then, if you have 7 or fewer cards in your hand, ＜Draw 1＞.
//!   [Main] Place this Tamer as any of your [Mother Eater]s' bottom digivolution card.
//! [Inherited]
//!   [All Turns] While this Digimon is [Mother Eater], it gains ＜Rush＞, ＜Alliance＞ and ＜Scapegoat＞.
//! Q&A: Q4965 — the "then ＜Draw 1＞" part requires paying the "by suspending this Tamer" cost; if you
//!   don't suspend, you get neither the memory nor the draw.

use crate::card_query::catalog::bt22_095 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_095::SUSPEND_GATE;

/// INH `[All Turns]` grant: while the HOST is named [Mother Eater], it gains ＜Rush＞/＜Alliance＞/
/// ＜Scapegoat＞. Reads only the host's static top-card name (no keyword/DP read — no recursion).
fn mother_eater_grant_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| d.matches_name(&query::NAME_EXACT_1))
}

/// box1 `[Your Turn]`: when an [Eater]-trait Digimon of yours is played, by suspending this Tamer, gain
/// 1 memory; then if hand ≤ 7, ＜Draw 1＞.
fn eater_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let CardPlayFacts { iid, player, .. } = play.receipt();
        if *player != ctx.controller {
            return false; // "your" Digimon
        }
        let is_eater = top_card_def(ctx.game, ctx.registry, iid.clone())
            .is_some_and(|d| crate::card_query::catalog::bt22_095::TRAIT_EXACT_1.matches(&d));
        if !is_eater {
            return false;
        }
        true
    })
}

const EATER_PLAYED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        // §15-7 / Q4965: the "by suspending this Tamer" cost is unavailable when already suspended, and
        // declining it forgoes BOTH the memory AND the draw.
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if is_suspended(ctx.game, me) || false {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::then_sequence(
                vec![Op::GainMemory {
                    player: ctx.controller,
                    delta: 1,
                }],
                |ctx, _| {
                    if ctx.game.hand_len(ctx.controller) <= 7 {
                        Ok(Outcome::Sequence(vec![Op::Draw {
                            player: ctx.controller,
                            n: 1,
                        }]))
                    } else {
                        Ok(Outcome::Nothing)
                    }
                },
            ))
        }),
    }),
};

use crate::decision::prompt::catalog::bt22_095::PLACE_HOST_PICK;

/// Your [Mother Eater]s (battle or breeding) — the hosts this Tamer may place itself under.
fn mother_eater_hosts(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller)
        .chain(ctx.game.breeding(ctx.controller))
        .filter(|inst| {
            field_top_card_def(ctx.game, ctx.registry, inst.iid())
                .is_some_and(|d| d.matches_name(&query::NAME_EXACT_1))
        })
        .map(|inst| inst.iid())
        .collect()
}

/// `[Main]` is offered only while you control a [Mother Eater] to place this Tamer under.
fn has_mother_eater_host(ctx: &Ctx) -> bool {
    !mother_eater_hosts(ctx).is_empty()
}

/// `[Main]` Place this Tamer as any of your [Mother Eater]s' bottom digivolution card
/// (`Op::PlaceUnderAsDigivolution` — a Tamer source, host resolved via `find_field_instance` so a
/// breeding-area [Mother Eater] qualifies).
fn main_place_under_mother_eater(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let hosts = mother_eater_hosts(ctx);
    if hosts.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let host = if hosts.len() == 1 {
        hosts[0].clone()
    } else {
        let Some(h) = ctx
            .pick_from_iids_prompt(hosts, 1, 1, &PLACE_HOST_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        h
    };
    Ok(Outcome::Sequence(vec![Op::PlaceUnderAsDigivolution {
        source: me,
        host,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-095",
    name: "末堂アケミ",
    card_type: CardType::Tamer,
    colors: &[Color::White],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::CS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[0],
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
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Place this Tamer as any of your [Mother Eater]s' bottom digivolution card.",
                "【メイン】このテイマーを自分の「マザー・イーター」の進化元の下に置く。",
                "【主要】將此馴獸師放置在我方「母體・侵蝕者」的進化元下面。",
                "【主要】将此驯兽师置于我方“侵食者母体”的进化源最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When any of your Digimon with the [Eater] trait are played, by suspending this Tamer, gain 1 memory. Then, if you have 7 or fewer cards in your hand, ＜Draw 1＞.",
                "【自分のターン】特徴に「イーター」を持つ自分のデジモンが登場したとき、このテイマーをレストさせることで、メモリー+1。その後、自分の手札が7枚以下なら、≪1ドロー≫。",
                "【我方回合】我方擁有「侵蝕者」特徵的數碼寶貝登場時，使此馴獸師休息，記憶體+1。之後，若我方手牌在7張卡片以下，《1抽》。",
                "【我方的回合】当我方拥有“侵食者”特征的数码宝贝登场时，可将此驯兽师转换为休息状态，并使内存值+1。此后，若我方持有的手牌不多于7张，则《抽1张卡》。",
            ),
        },
    ],
    effects: &[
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
        Effect::staged(
            When::WhenPlayed,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(eater_played_trigger)),
                stages: &EATER_PLAYED_STAGES,
            },
        ),
        // [Main] place this Tamer under your [Mother Eater] — offered only when you control one.
        Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtActivation(has_mother_eater_host)),
                run: |ctx| main_place_under_mother_eater(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: mother_eater_grant_condition,
            grants: &[
                Modifier::Keyword(Property::Rush),
                Modifier::Keyword(Property::Alliance),
                Modifier::Keyword(Property::Scapegoat),
            ],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static EATER: CardDef = CardDef {
        number: "T-EATER",
        name: "Eatermon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::CS],
        form: Form::Eater,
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
    // A stand-in [Mother Eater] host (the grant keys on the printed NAME).
    static MOTHER_EATER: CardDef = CardDef {
        number: "T-ME",
        name: "マザー・イーター",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(20),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10; // above the [Eater]'s play cost of 4
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-095"])); // Akemi, unsuspended
        g
    }

    // [Your Turn]: an [Eater] Digimon is played, hand ≤ 7 → suspend, gain 1 memory, draw 1.
    #[test]
    fn eater_played_suspends_gains_memory_and_draws() {
        let reg = Registry::new(vec![&CARD, &EATER, &PLAIN, &MOTHER_EATER]);
        let mut g = base();
        g.players[0].hand = vec!["T-EATER".into()];
        g.players[0].deck = vec!["T-PLAIN".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Bool(true)], // pay the "by suspending this Tamer" cost
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost suspended Akemi"
        );
        assert_eq!(c.memory, 7, "10 − 4 (play) + 1 (gain)");
        assert_eq!(c.players[0].hand, vec!["T-PLAIN".to_string()], "＜Draw 1＞");
    }

    // Q4965's other half: with 8 cards left in hand the "then" clause does not draw.
    #[test]
    fn eater_played_no_draw_when_hand_over_seven() {
        let reg = Registry::new(vec![&CARD, &EATER, &PLAIN, &MOTHER_EATER]);
        let mut g = base();
        // 1 [Eater] + 8 fillers: after the play the hand is 8, one over the threshold.
        g.players[0].hand = vec!["T-EATER".into()];
        g.players[0].hand.extend(vec!["T-PLAIN".into(); 8]);
        g.players[0].deck = vec!["T-PLAIN".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Bool(true)],
        );
        let c = e.committed();
        assert_eq!(c.memory, 7, "the memory gain still happened");
        assert_eq!(c.players[0].deck.len(), 1, "no draw with 8 cards in hand");
        assert_eq!(c.players[0].hand.len(), 8);
    }

    // Declining the cost forgoes BOTH halves (Q4965).
    #[test]
    fn declining_the_suspend_cost_gains_nothing() {
        let reg = Registry::new(vec![&CARD, &EATER, &PLAIN, &MOTHER_EATER]);
        let mut g = base();
        g.players[0].hand = vec!["T-EATER".into()];
        g.players[0].deck = vec!["T-PLAIN".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Bool(false)],
        );
        let c = e.committed();
        assert_eq!(c.memory, 6, "only the play cost was paid");
        assert_eq!(c.players[0].deck.len(), 1);
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended)
        );
    }

    // "your Digimon with the [Eater] trait": a plain Digimon's play never opens the window.
    #[test]
    fn non_eater_play_is_no_op() {
        let reg = Registry::new(vec![&CARD, &EATER, &PLAIN, &MOTHER_EATER]);
        let mut g = base();
        g.players[0].hand = vec!["T-PLAIN".into()];
        g.players[0].deck = vec!["T-PLAIN".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert_eq!(c.memory, 6);
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended)
        );
    }

    // [Security]: the revealed Akemi plays itself onto its owner's field for free (not trashed).
    #[test]
    fn security_plays_akemi_for_free() {
        let reg = Registry::new(vec![&CARD, &EATER, &PLAIN, &MOTHER_EATER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-PLAIN"])); // the attacker
        g.players[1].security = vec!["BT22-095".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(c.players[1].security.is_empty());
        assert!(c.players[1].trash.is_empty(), "played, not trashed");
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT22-095"))
        );
    }

    // INH grant: the host is [Mother Eater] → ＜Rush＞/＜Alliance＞/＜Scapegoat＞.
    #[test]
    fn inherited_grants_keywords_to_mother_eater_host() {
        let reg = Registry::new(vec![&CARD, &MOTHER_EATER, &PLAIN]);
        let mut g = Game::new();
        // host top = Mother Eater, Akemi under it.
        g.players[0].battle.push(inst(1, &["BT22-095", "T-ME"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Rush));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Alliance));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Scapegoat));
    }

    // INH grant: a NON-[Mother Eater] host gets nothing.
    #[test]
    fn inherited_grants_nothing_to_other_host() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT22-095", "T-PLAIN"]));
        assert!(!crate::has_keyword(&g, &reg, 1, Property::Rush));
        assert!(!crate::has_keyword(&g, &reg, 1, Property::Scapegoat));
    }

    // [Main]: Akemi (a Tamer) places itself under your [Mother Eater] (forced host when only one).
    #[test]
    fn main_places_self_under_mother_eater() {
        let reg = Registry::new(vec![&CARD, &MOTHER_EATER, &PLAIN]);
        let mut g = base();
        g.players[0].battle.push(inst(2, &["T-ME"])); // your [Mother Eater]
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::ActivateMain { iid: 1 }, &[]);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Akemi left"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack().to_vec()),
            Some(vec!["BT22-095".to_string(), "T-ME".to_string()]),
            "Akemi became the BOTTOM digivolution card"
        );
    }

    // [Main] is NOT offered while you control no [Mother Eater] — the same projection the server
    // uses to decide what a player may click.
    #[test]
    fn main_not_offered_without_mother_eater() {
        let reg = Registry::new(vec![&CARD, &MOTHER_EATER, &PLAIN]);
        let mut g = base();
        g.players[0].battle.push(inst(2, &["T-PLAIN"]));
        assert!(
            !crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 })
        );
    }

    fn suspend_locked(mut i: Instance) -> Instance {
        i.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        i
    }

    // §15-7-2: a Tamer that cannot be suspended pays nothing, so neither half arrives.
    #[test]
    fn a_suspend_locked_akemi_gains_nothing_cannot_be_chosen() {
        let reg = Registry::new(vec![&CARD, &EATER, &PLAIN, &MOTHER_EATER]);
        let mut g = base();
        g.players[0].battle.clear();
        g.players[0]
            .battle
            .push(suspend_locked(inst(1, &["BT22-095"])));
        g.players[0].hand = vec!["T-EATER".into()];
        g.players[0].deck = vec!["T-PLAIN".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended)
        );
        assert_eq!(c.memory, 6, "10 - 4 (play) and nothing back");
        assert!(c.players[0].hand.is_empty(), "no draw for an unpaid cost");
        assert!(
            !e.events().iter().any(|ev| matches!(
                ev,
                ClientEvent::ProcessingConditionUnmet { source, owner: 0 }
                    if source.card.as_deref() == Some("BT22-095")
            )),
            "an unavailable cost is not attempted: {:?}",
            e.events()
        );
    }
}
