//! EX10-023 Quartzmon ACE（クオーツモンACE） — Digimon / Green·Black / Lv.7 / DP 15000 / play cost 9 / Mega / Unknown /
//!   [Unidentified].
//! Digivolve (standard): Green·Black Lv.6: Cost 5 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] While you have [Ryoma Mogami], from [Astamon]: Cost 7.
//! [Effect]
//!   {Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the
//!     cost.)
//!   [On Play] [When Digivolving] Suspend all other Digimon and Tamers.
//!   [When Digivolving] [When Attacking] [Once Per Turn] Delete 1 of your opponent's suspended Digimon.
//!   [All Turns] Other than this Digimon, no Digimon or Tamers can unsuspend in the unsuspend phase.
//! [Rule] ＜Overflow (-5)＞ (Lose 5 memory when this card moves from the field or from under a card to another area.)
//! [Inherited] (none) / [Security] (none)
//! References: §4-19.
//!
//! Q&A references: Q5074, Q5075.

use crate::card_query::catalog::ex10_023 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_023::DELETE_PICK;

/// A field Digimon (incl. DigiEgg, §4-3-1) OR a Tamer — the "all Digimon and all Tamers" universe.
fn is_digimon_or_tamer(def: &FieldCard) -> bool {
    def.is_digimon() || def.is_tamer()
}

/// The `[All Turns]` recipient predicate (used by the two `Scope`s; the `&Instance` is unused).
fn is_digimon_or_tamer_inst(def: &FieldCard<'_>, _inst: crate::CardInstanceRead<'_>) -> bool {
    is_digimon_or_tamer(def)
}

/// SDC condition: "while you have [Ryoma Mogami]" — the controller has a field Tamer named
/// [Ryoma Mogami] (§A7 alias-aware).
fn has_ryoma_mogami(c: &PersistentCtx) -> bool {
    c.game.battle(c.controller).any(|inst| {
        top_card_def(c.game, c.registry, inst.iid())
            .is_some_and(|d| d.is_tamer() && d.matches_name(&query::PRINTED_1))
    })
}

/// `{Hand}[Counter] ＜Blast Digivolve＞`: a source Digimon may digivolve into this card for free.
fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("EX10-023");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_DIGIVOLVE_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index: match ctx.activating_hand_idx() {
            Some(index) => index,
            None => return Ok(Outcome::Nothing),
        },
        payment: Payment::WithoutPaying,
    }]))
}

/// `[On Play]`/`[When Digivolving]`: suspend all OTHER Digimon and Tamers (both sides, self excluded).
fn suspend_all_others(ctx: &Ctx) -> RunResult {
    let me = ctx.self_iid.clone();
    let mut ops: Vec<Op> = Vec::new();
    let mut batch_targets = Vec::new();
    for __seat in 0..2usize {
        for inst in ctx.game.battle(__seat) {
            if Some(inst.iid()) == me {
                continue;
            }
            if top_card_def(ctx.game, ctx.registry, inst.iid())
                .is_some_and(|d| is_digimon_or_tamer(&d))
            {
                batch_targets.push(inst.iid());
            }
        }
    }
    ops.extend(
        Simultaneous::Suspend {
            targets: batch_targets,
        }
        .into_ops(),
    );
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// `[When Digivolving]`/`[When Attacking][Once Per Turn]`: delete 1 opponent SUSPENDED Digimon.
fn delete_opp_suspended(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(
        Filter::opponent_digimon().suspended(true),
        false,
        &DELETE_PICK,
    )? {
        Some(target) => Ok(Outcome::Sequence(vec![Op::Delete { iid: target }])),
        None => Ok(Outcome::Nothing),
    }
}
pub static CARD: CardDef = CardDef {
    number: "EX10-023",
    name: "クオーツモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Unknown,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(9),
    digivolve: &[
        // §4-24: the printed Green·Black Lv.6 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::UNIDENTIFIED],
    also_named: &["クオーツモン"],
    properties: &[Property::BlastDigivolve, Property::Overflow(5)],
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::Condition,
        // SDC: while you have [Ryoma Mogami], from [Astamon]: Cost 7 (ignoring requirements).
        from_name: Some("アスタモン"),
        from_name_contains: None,
        from_pred: None,
        cost: 7,
        condition: has_ryoma_mogami,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "{手札}【カウンター】",
                "｛手牌｝【反擊】",
                "{手牌}【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the cost.)",
                "{手札}【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "｛手牌｝【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "{手牌}【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[4, 3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターンに1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] Delete 1 of your opponent's suspended Digimon.",
                "【進化時】【アタック時】[ターンに1回]レスト状態の相手のデジモン1体を消滅させる。",
                "【進化時】【攻擊時】［每回合1次］消滅對方1隻休息狀態的數碼寶貝。",
                "【进化时】【攻击时】[每回合1次]消灭对方1只休息状态的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Suspend all other Digimon and Tamers.",
                "【登場時】【進化時】他のデジモンとテイマー全てをレストさせる。",
                "【登場時】【進化時】使其他的數碼寶貝和馴獸師全數休息。",
                "【登场时】【进化时】将其它的所有数码宝贝和驯兽师转换为休息状态。",
            ),
        },
    ],
    effects: {
        static BOX_0: EffectBox = EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| delete_opp_suspended(ctx),
        };
        &[
            Effect::hand(
                HandTiming::Counter,
                EffectProgram {
                    turn: TurnScope::Unmarked,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| hand_counter_blast(ctx),
                },
            ),
            Effect::new(
                When::OnPlay,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| suspend_all_others(ctx),
                },
            ),
            Effect::new(
                When::WhenDigivolving,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| suspend_all_others(ctx),
                },
            ),
            BOX_0.at(When::WhenDigivolving),
            BOX_0.at(When::WhenAttacking),
        ]
    },
    persistent: &[
        // Own side, self excluded.
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourOtherMatching(is_digimon_or_tamer),
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |pctx| pctx.game.phase() == Phase::Unsuspend,
                grants: &[Modifier::Restrict(Restriction::Unsuspend)],
            },
        },
        // Opponent side.
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::OpponentInstanceMatching(is_digimon_or_tamer_inst),
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |pctx| pctx.game.phase() == Phase::Unsuspend,
                grants: &[Modifier::Restrict(Restriction::Unsuspend)],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Green Lv.6 source (satisfies the printed line).
    static SRC6: CardDef = CardDef {
        number: "T-SRC6",
        name: "Src6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // An [Astamon] Lv.5 (the SDC conditional source — Lv.5, so NOT a printed-line source).
    static ASTAMON: CardDef = CardDef {
        number: "T-ASTA",
        name: "アスタモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static RYOMA: CardDef = CardDef {
        number: "T-RYO",
        name: "最上リョウマ",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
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
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OTM",
        name: "Opptamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // An inert security card: a Tamer is trashed on a check (§13-1-8-2) — no security battle.
    static SEC_TAMER: CardDef = CardDef {
        number: "T-STM",
        name: "Sectamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![
            &CARD, &SRC6, &ASTAMON, &RYOMA, &OPP, &OPP_TAMER, &SEC_TAMER,
        ])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.next_iid = 100;
        g.players[0].deck = vec!["T-OPP".into(); 4]; // §8-1-3 digivolve draw
        g
    }

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.level, 7);
        assert_eq!(CARD.also_named, &["クオーツモン"]);
        assert!(CARD.properties.contains(&Property::BlastDigivolve));
        assert!(CARD.properties.contains(&Property::Overflow(5)));
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() == 1),
            "dual-colour = OR lines"
        );
        assert_eq!(
            CARD.conditional_digivolve_from.len(),
            1,
            "the SDC conditional line"
        );
        assert_eq!(
            CARD.persistent.len(),
            2,
            "the two-side unsuspend-lock grant"
        );
    }

    // [On Play]: suspend all OTHER Digimon and Tamers (both sides); Quartzmon itself stays
    // unsuspended. Only the [On Play] box fires on a play, so nothing is deleted.
    #[test]
    fn on_play_suspends_all_others() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 11; // play cost 9
        g.players[0].battle.push(inst(2, &["T-OTM"], false)); // your Tamer
        g.players[0].hand = vec!["EX10-023".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        g.players[1].battle.push(inst(11, &["T-OTM"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended)
        );
        assert!(c.players[1].battle.iter().all(|i| i.suspended));
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.stack_top().is_some_and(|t| t == "EX10-023"))
                .is_some_and(|i| !i.suspended),
            "self is excluded"
        );
        assert_eq!(c.memory, 11 - 9);
    }

    // The SDC conditional line, end to end: while you control a [Ryoma Mogami], a Lv.5 [Astamon] —
    // which the printed Green·Black Lv.6 line would reject — digivolves into Quartzmon for 7. Both
    // [When Digivolving] boxes then run: everything else suspends, and one of the freshly suspended
    // opponents is deleted.
    #[test]
    fn sdc_astamon_line_then_suspends_all_and_deletes_one() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 11;
        g.players[0].battle.push(inst(1, &["T-ASTA"], false));
        g.players[0].battle.push(inst(2, &["T-RYO"], false)); // the SDC condition
        g.players[0].hand = vec!["EX10-023".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        g.players[1].battle.push(inst(11, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Number(2), Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX10-023"),
            "the Lv.5 [Astamon] source was accepted by the conditional line"
        );
        assert!(
            c.players[1].battle.iter().all(|i| i.iid != 10),
            "one of the suspended opponents was deleted"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .is_some_and(|i| i.suspended)
        );
        assert_eq!(c.memory, 11 - 7, "the SDC [Astamon] line costs 7");
    }

    // Without [Ryoma Mogami] the conditional line is not offered at all, so the same digivolution is
    // simply not a legal action.
    #[test]
    fn sdc_line_needs_ryoma() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 11;
        g.players[0].battle.push(inst(1, &["T-ASTA"], false));
        g.players[0].hand = vec!["EX10-023".into()];
        assert!(
            !crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                }),
            "no [Ryoma Mogami] → the Lv.5 [Astamon] can't reach Quartzmon"
        );
    }

    // [When Attacking][OPT]: delete 1 of the opponent's SUSPENDED Digimon; the unsuspended one is
    // never a candidate.
    #[test]
    fn attacking_deletes_one_suspended_opponent() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["EX10-023"], false));
        g.players[1].battle.push(inst(10, &["T-OPP"], true)); // suspended
        g.players[1].battle.push(inst(11, &["T-OPP"], false)); // unsuspended
        g.players[1].security = vec![SecCard::down("T-STM".into()); 2];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert!(c.players[1].battle.iter().all(|i| i.iid != 10));
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "only the picked target left the board"
        );
        // NOTE: iid 11 surviving here is NOT evidence that it was un-targetable — the script never
        // picked it either way. `delete_only_suspended_opponent` below carries that claim.
    }

    // "1 of your opponent's SUSPENDED Digimon" — unsuspended is EXCLUDED from the candidate pool,
    // not merely unchosen. The opponent's only Digimon is unsuspended, so the filter empties the
    // pool and `choose_iids` returns without asking; the attack still resolves (security check),
    // which proves the [When Attacking] box was reached rather than skipped.
    // REVERT-PROOF: drop `.suspended(true)` and iid 10 becomes the forced single candidate — the
    // engine raises a ChooseDigimon pause this empty script has no answer for.
    #[test]
    fn delete_only_suspended_opponent() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["EX10-023"], false));
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // UNSUSPENDED → not a target
        g.players[1].security = vec![SecCard::down("T-STM".into()); 2];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[], // no delete question is ever asked
        );
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the attack resolved, so the [When Attacking] box did run"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "an unsuspended opponent Digimon is not a legal target for this delete"
        );
    }

    // {Hand}[Counter] ＜Blast Digivolve＞: while the opponent attacks, Quartzmon comes out of the hand
    // onto one of your Digimon for free — and the digivolution's boxes then run.
    #[test]
    fn hand_counter_blast_digivolves_a_source_for_free() {
        let reg = reg();
        let mut g = base_game();
        g.turn = 1; // the OPPONENT's turn — the counter window belongs to p0
        g.memory = -3;
        g.players[0].battle.push(inst(1, &["T-SRC6"], false)); // the blast source
        g.players[0].hand = vec!["EX10-023".into()];
        g.players[0].security = vec![SecCard::down("T-STM".into()); 2];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
            &[
                // §11-3-1: the counter window IS the declaration.
                Answer::Indices(vec![0]),
                Answer::Iids(vec![1]),
                Answer::Number(2),      // take the blast
                Answer::Iids(vec![10]), // the attacker is suspended → the delete target
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX10-023"),
        );
        assert!(c.players[1].battle.is_empty(), "the attacker was deleted");
        assert_eq!(c.memory, -3, "＜Blast Digivolve＞ pays no cost");
    }

    // [All Turns]: every OTHER Digimon/Tamer (both sides) carries the can't-unsuspend restriction;
    // Quartzmon itself does NOT. REVERT-PROOF via the self-exclusion check.
    #[test]
    fn all_turns_locks_every_other_unsuspend() {
        let reg = Registry::new(vec![&CARD, &OPP, &OPP_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["EX10-023"], true)); // self (suspended, but self-excluded)
        g.players[0].battle.push(inst(2, &["T-OTM"], true)); // your Tamer
        g.players[1].battle.push(inst(10, &["T-OPP"], true)); // opp Digimon
        g.players[1].battle.push(inst(11, &["T-OTM"], true)); // opp Tamer
        let lock = Modifier::Restrict(Restriction::Unsuspend);
        assert!(
            crate::collect_modifiers(&g, &reg, 2).contains(&lock),
            "your other Tamer locked"
        );
        assert!(
            crate::collect_modifiers(&g, &reg, 10).contains(&lock),
            "opp Digimon locked"
        );
        assert!(
            crate::collect_modifiers(&g, &reg, 11).contains(&lock),
            "opp Tamer locked"
        );
        assert!(
            !crate::collect_modifiers(&g, &reg, 1).contains(&lock),
            "Quartzmon itself is NOT locked (other than this Digimon)"
        );
        g.phase = Phase::Main;
        for iid in [1, 2, 10, 11] {
            assert!(
                !crate::collect_modifiers(&g, &reg, iid).contains(&lock),
                "Main-phase effect unsuspends remain legal"
            );
        }
    }

    #[test]
    fn quartzmon_allows_maneuvermon_activity_in_main_phase() {
        let registry = crate::card_registry();
        for seat in [0, 1] {
            let mut game = crate::cards::common::choice_obligation_game(10, 100);
            game.players[0]
                .battle
                .push(Instance::new(1, vec!["EX11-033".into(), "BT1-082".into()]));
            game.players[1]
                .battle
                .push(Instance::new(10, vec!["ST1-03".into()]).with_suspended(true));
            game.players[1]
                .battle
                .push(Instance::new(11, vec!["EX10-023".into()]));
            let mut engine = Engine::new(
                crate::cards::common::choice_obligation_seat(game, seat),
                &registry,
            );
            crate::cards::common::act_scripted(
                &mut engine,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Digimon(10),
                },
                &[Answer::Bool(true)],
            );
            assert!(
                !engine.game().players[seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .unwrap()
                    .suspended,
                "Quartzmon restricts the Unsuspend phase, not this Main-phase inherited effect"
            );
            assert!(
                !engine.game().players[1 - seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 10)
            );
        }
    }
    #[test]
    fn quartzmon_blocks_both_phase_sweeps_with_restore() {
        let registry = Registry::new(crate::cards::all_cards());
        for source_owner in [0, 1] {
            for turn in [0, 1] {
                let mut g = Game::new();
                g.turn = turn;
                g.phase = Phase::Unsuspend;
                g.turn_count = 6;
                g.memory = if turn == 0 { 3 } else { -3 };
                g.next_iid = 20;
                for player in &mut g.players {
                    player.deck = vec!["ST1-03".into(); 8];
                }
                g.players[source_owner].battle =
                    vec![inst(1, &["EX10-023"], true), inst(2, &["BT2-065"], true)];
                g.players[1 - source_owner].battle = vec![inst(10, &["BT2-065"], true)];
                let engine = Engine::new(g, &registry);
                let snapshot = serde_json::to_vec(&engine.snapshot()).unwrap();
                let mut engine =
                    Engine::restore(serde_json::from_slice(&snapshot).unwrap(), &registry);
                assert_eq!(engine.act(Action::OpenTurn), StepResult::Idle);
                assert_eq!(engine.game().phase, Phase::Main);
                assert_eq!(engine.game().turn, turn);
                assert_eq!(
                    engine.game().players[source_owner]
                        .battle
                        .iter()
                        .find(|i| i.iid == 1)
                        .map(|i| i.suspended),
                    Some(turn != source_owner),
                    "Quartzmon excludes itself; only its own automatic sweep unsuspends it"
                );
                for (owner, iid) in [(source_owner, 2), (1 - source_owner, 10)] {
                    assert!(
                        engine.game().players[owner]
                            .battle
                            .iter()
                            .find(|i| i.iid == iid)
                            .is_some_and(|i| i.suspended),
                        "both the turn player's sweep and the other player's Reboot are restricted"
                    );
                }
            }
        }
    }
    fn finish_overflow_scenario<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        mut result: StepResult,
    ) {
        for _ in 0..64 {
            if result != StepResult::AwaitDecision {
                assert_eq!(result, StepResult::Idle);
                return;
            }
            let question = engine.decision().expect("pending real decision");
            let answer = match question.kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(i32::try_from(options.len()).expect("bounded effect count"))
                }
                _ => crate::card_test_choices::first_complete_selection(&question.kind),
            };
            result = crate::card_deadline_test_support::answer(engine, registry, answer);
        }
        panic!("overflow scenario did not finish");
    }

    fn quartz_security_exit(owner: usize, security: &str, returns_to_hand: bool) {
        use crate::card_deadline_test_support as witness;
        let registry = crate::card_registry();
        let mut game = witness::game(owner);
        game.memory = if owner == 0 { 7 } else { -7 };
        game.players[owner].battle = vec![witness::instance(1, &["EX10-023"])];
        game.players[1 - owner].security = vec![SecCard::down(security.into())];
        let mut engine = Engine::new(game, &registry);
        let result = witness::act(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
        );
        finish_overflow_scenario(&mut engine, &registry, result);
        assert!(engine.game().players[owner].battle.is_empty());
        if returns_to_hand {
            assert!(
                engine.game().players[owner]
                    .hand
                    .iter()
                    .any(|card| card == "EX10-023")
            );
        } else {
            assert!(
                engine.game().players[owner]
                    .trash
                    .iter()
                    .any(|card| card == "EX10-023")
            );
        }
        assert_eq!(
            engine.game().memory,
            if owner == 0 { 2 } else { -2 },
            "4-19: the leaving Quartzmon ACE pays its printed five memory"
        );
        let memory_events: Vec<_> = engine
            .events()
            .iter()
            .filter_map(|event| match event {
                ClientEvent::MemoryChanged { to } => Some(*to),
                _ => None,
            })
            .collect();
        assert_eq!(memory_events, vec![if owner == 0 { 2 } else { -2 }]);
    }

    #[test]
    fn gaia_force_security_deletion_pays_five_memory() {
        for owner in [0, 1] {
            quartz_security_exit(owner, "ST1-16", false);
        }
    }

    #[test]
    fn cocytus_security_bounce_pays_five_memory() {
        for owner in [0, 1] {
            quartz_security_exit(owner, "ST2-16", true);
        }
    }

    #[test]
    fn lost_security_battle_pays_only_the_field_ace_overflow() {
        for owner in [0, 1] {
            quartz_security_exit(owner, "BT17-077", false);
        }
    } // Test-only movement controller. These modes exercise public Engine actions, not printed card effects.
    static MOVEMENT_PROMPT: PromptRef = PromptRef::new(
        "Choose test movement",
        "Choose test movement",
        "Choose test movement",
        "Choose test movement",
    );
    static MOVE_DELETE: PromptRef = PromptRef::new("Delete", "Delete", "Delete", "Delete");
    static MOVE_HAND: PromptRef = PromptRef::new(
        "Return field to hand",
        "Return field to hand",
        "Return field to hand",
        "Return field to hand",
    );
    static MOVE_UNDER_TRASH: PromptRef = PromptRef::new(
        "Trash under cards",
        "Trash under cards",
        "Trash under cards",
        "Trash under cards",
    );
    static MOVE_LINK_TRASH: PromptRef =
        PromptRef::new("Trash links", "Trash links", "Trash links", "Trash links");
    static MOVE_PLACE: PromptRef = PromptRef::new(
        "Place field under",
        "Place field under",
        "Place field under",
        "Place field under",
    );
    static MOVE_ROTATE: PromptRef = PromptRef::new(
        "Place top as bottom",
        "Place top as bottom",
        "Place top as bottom",
        "Place top as bottom",
    );
    static MOVE_ATTACH: PromptRef = PromptRef::new(
        "Place hand under",
        "Place hand under",
        "Place hand under",
        "Place hand under",
    );
    static MOVE_PLAY: PromptRef = PromptRef::new(
        "Play under card",
        "Play under card",
        "Play under card",
        "Play under card",
    );
    static MOVE_IMMUNE: PromptRef = PromptRef::new(
        "Return opponent to hand",
        "Return opponent to hand",
        "Return opponent to hand",
        "Return opponent to hand",
    );
    static MOVE_LINK_UNDER: PromptRef = PromptRef::new(
        "Place link under",
        "Place link under",
        "Place link under",
        "Place link under",
    );
    static MOVE_DECK: PromptRef = PromptRef::new(
        "Return field to deck",
        "Return field to deck",
        "Return field to deck",
        "Return field to deck",
    );
    static MOVE_UNDER_HAND: PromptRef = PromptRef::new(
        "Return under to hand",
        "Return under to hand",
        "Return under to hand",
        "Return under to hand",
    );
    static MOVE_UNDER_DECK: PromptRef = PromptRef::new(
        "Return under to deck",
        "Return under to deck",
        "Return under to deck",
        "Return under to deck",
    );

    fn movement_control(ctx: &Ctx) -> RunResult {
        let mode = ctx.pick_mode_prompt(
            &[
                &MOVE_DELETE,
                &MOVE_HAND,
                &MOVE_UNDER_TRASH,
                &MOVE_LINK_TRASH,
                &MOVE_PLACE,
                &MOVE_ROTATE,
                &MOVE_ATTACH,
                &MOVE_PLAY,
                &MOVE_IMMUNE,
                &MOVE_LINK_UNDER,
                &MOVE_DECK,
                &MOVE_UNDER_HAND,
                &MOVE_UNDER_DECK,
            ],
            &MOVEMENT_PROMPT,
        )?;
        let targets = ctx.all_digimons(if mode == 8 {
            Filter::opponent_digimon()
        } else {
            Filter::your_digimon().exclude(ctx.self_iid.clone())
        });
        let Some(target) = targets.first().cloned() else {
            return Ok(Outcome::Nothing);
        };
        let op = match mode {
            0 => Op::Delete { iid: target },
            1 | 8 => Op::ReturnToHand { iid: target },
            2 => Op::TrashBottomDigivolution {
                iid: target,
                count: Declared::All,
            },
            3 => Op::TrashLinks {
                iid: target,
                amount: LinkTrashAmount::All,
                picked: false,
            },
            4 => {
                let Some(host) = targets.get(1).cloned() else {
                    return Ok(Outcome::Nothing);
                };
                Op::PlaceUnderAsDigivolution {
                    source: target,
                    host,
                }
            }
            5 => Op::PlaceOwnTopStackAsBottomDigivolution { iid: target },
            6 => Op::PlaceHandCardUnderAsDigivolution {
                host: target,
                hand_index: 0,
                bottom: true,
            },
            7 | 11 | 12 => {
                let Some(card) =
                    crate::cards::common::pick_under_card(ctx, target, |_| true, &MOVEMENT_PROMPT)?
                else {
                    return Ok(Outcome::Nothing);
                };
                if mode == 7 {
                    Op::PlayUnderCardAsDigimon {
                        card,
                        payment: Payment::WithoutPaying,
                        trigger_on_play: true,
                        then_grant: None,
                    }
                } else {
                    Op::ReturnDigivolutionCardToHand {
                        card,
                        to_deck_bottom: mode == 12,
                    }
                }
            }
            9 => Op::PlaceLinkCardUnder {
                iid: target,
                picked: false,
            },
            10 => Op::ReturnToDeckBottom {
                iid: target,
                top: false,
            },
            _ => return Ok(Outcome::Nothing),
        };
        Ok(Outcome::Sequence(vec![op]))
    }

    static MOVEMENT_CONTROL: CardDef = CardDef {
        number: "T-OVERFLOW-MOVER",
        name: "Test movement controller",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| movement_control(ctx),
            },
        )],
        ..CardDef::EMPTY
    };

    // Test-only protection makes the attempted movement fail without moving the attached real ACE.
    static IMMUNE_CONTROL: CardDef = CardDef {
        number: "T-OVERFLOW-IMMUNE",
        name: "Test protected host",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(7),
        dp: CardNumber::new(16000),
        play_cost: CardNumber::new(15),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Immune(Immunity::OpponentDigimonEffects)],
            },
        }],
        ..CardDef::EMPTY
    };

    fn movement_registry() -> Registry {
        let mut cards = crate::cards::all_cards();
        cards.extend([&MOVEMENT_CONTROL, &IMMUNE_CONTROL]);
        Registry::new(cards)
    }

    fn movement_game(owner: usize, stack: &[&str], links: &[&str]) -> Game {
        let mut game = crate::card_deadline_test_support::game(owner);
        game.memory = if owner == 0 { 7 } else { -7 };
        game.players[owner].battle = vec![
            crate::card_deadline_test_support::instance(1, stack)
                .with_links(links.iter().map(|id| (*id).into()).collect()),
            crate::card_deadline_test_support::instance(3, &[MOVEMENT_CONTROL.number]),
        ];
        game
    }

    fn move_in_scenario<'r>(engine: &mut Engine<'r>, registry: &'r Registry, mode: i32) {
        use crate::card_deadline_test_support as witness;
        assert_eq!(
            witness::act(engine, registry, Action::ActivateMain { iid: 3 }),
            StepResult::AwaitDecision
        );
        let result = witness::answer(engine, registry, Answer::Number(mode));
        finish_overflow_scenario(engine, registry, result);
    }

    fn assert_overflow_memory(engine: &Engine<'_>, owner: usize, value: i32, changes: &[i32]) {
        let sign = if owner == 0 { 1 } else { -1 };
        assert_eq!(engine.game().memory, value * sign);
        assert_eq!(
            engine
                .events()
                .iter()
                .filter_map(|event| match event {
                    ClientEvent::MemoryChanged { to } => Some(*to),
                    _ => None,
                })
                .collect::<Vec<_>>(),
            changes.iter().map(|value| value * sign).collect::<Vec<_>>()
        );
    }

    #[test]
    fn prepared_attached_ace_leaves_with_its_host_exactly_once() {
        let registry = movement_registry();
        for owner in [0, 1] {
            for linked in [false, true] {
                for mode in [0, 1, 10] {
                    let game = if linked {
                        movement_game(owner, &["BT21-101"], &["EX10-023"])
                    } else {
                        movement_game(owner, &["EX10-023", "BT21-101"], &[])
                    };
                    let mut engine = Engine::new(game, &registry);
                    move_in_scenario(&mut engine, &registry, mode);
                    assert_overflow_memory(&engine, owner, 2, &[2]);
                    assert!(
                        engine.game().players[owner]
                            .trash
                            .iter()
                            .any(|card| card == "EX10-023")
                    );
                }
            }
        }
    }

    #[test]
    fn prepared_under_and_link_cards_pay_on_individual_trash() {
        let registry = movement_registry();
        for owner in [0, 1] {
            for linked in [false, true] {
                let game = if linked {
                    movement_game(owner, &["BT21-101"], &["EX10-023"])
                } else {
                    movement_game(owner, &["EX10-023", "BT21-101"], &[])
                };
                let mut engine = Engine::new(game, &registry);
                move_in_scenario(&mut engine, &registry, if linked { 3 } else { 2 });
                assert_overflow_memory(&engine, owner, 2, &[2]);
                assert!(
                    engine.game().players[owner]
                        .battle
                        .iter()
                        .any(|i| i.iid == 1)
                );
            }
        }
    }

    #[test]
    fn entering_field_or_under_cards_is_not_an_overflow_exit() {
        use crate::card_deadline_test_support as witness;
        let registry = movement_registry();
        for owner in [0, 1] {
            let mut game = movement_game(owner, &["ST1-03"], &[]);
            game.memory = if owner == 0 { 10 } else { -10 };
            game.players[owner].hand = vec!["EX10-023".into()];
            let mut engine = Engine::new(game, &registry);
            let result = witness::act(
                &mut engine,
                &registry,
                Action::PlayFromHand {
                    player: owner,
                    idx: 0,
                },
            );
            finish_overflow_scenario(&mut engine, &registry, result);
            assert_overflow_memory(&engine, owner, 1, &[1]);
            let mut game = movement_game(owner, &["ST1-03"], &[]);
            game.players[owner].hand = vec!["EX10-023".into()];
            let mut engine = Engine::new(game, &registry);
            move_in_scenario(&mut engine, &registry, 6);
            assert_overflow_memory(&engine, owner, 7, &[]);
            move_in_scenario(&mut engine, &registry, 7);
            assert_overflow_memory(&engine, owner, 7, &[]);
            assert!(
                engine.game().players[owner]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().is_some_and(|card| card == "EX10-023"))
            );
        }
    }

    #[test]
    fn moving_field_or_link_to_under_then_reexposing_does_not_pay() {
        let registry = movement_registry();
        for owner in [0, 1] {
            let mut game = movement_game(owner, &["EX10-023"], &[]);
            game.players[owner].battle.insert(
                1,
                crate::card_deadline_test_support::instance(2, &["ST1-03"]),
            );
            let mut engine = Engine::new(game, &registry);
            move_in_scenario(&mut engine, &registry, 4);
            assert_overflow_memory(&engine, owner, 7, &[]);
            move_in_scenario(&mut engine, &registry, 5);
            assert_overflow_memory(&engine, owner, 7, &[]);
            move_in_scenario(&mut engine, &registry, 0);
            assert_overflow_memory(&engine, owner, 2, &[2]);
            let game = movement_game(owner, &["BT21-101"], &["EX10-023"]);
            let mut engine = Engine::new(game, &registry);
            move_in_scenario(&mut engine, &registry, 9);
            assert_overflow_memory(&engine, owner, 7, &[]);
            move_in_scenario(&mut engine, &registry, 2);
            assert_overflow_memory(&engine, owner, 2, &[2]);
        }
    }

    #[test]
    fn under_card_return_to_hand_or_deck_pays_once() {
        let registry = movement_registry();
        for owner in [0, 1] {
            for mode in [11, 12] {
                let mut engine = Engine::new(
                    movement_game(owner, &["EX10-023", "BT21-101"], &[]),
                    &registry,
                );
                move_in_scenario(&mut engine, &registry, mode);
                assert_overflow_memory(&engine, owner, 2, &[2]);
                let player = &engine.game().players[owner];
                assert!(if mode == 11 {
                    player.hand.iter().any(|card| card == "EX10-023")
                } else {
                    player.deck.iter().any(|card| card == "EX10-023")
                });
            }
        }
    }

    #[test]
    fn failed_movement_keeps_the_prepared_ace_and_memory() {
        let registry = movement_registry();
        for owner in [0, 1] {
            let mut game = movement_game(owner, &["ST1-03"], &[]);
            game.players[1 - owner].battle = vec![crate::card_deadline_test_support::instance(
                10,
                &["EX10-023", IMMUNE_CONTROL.number],
            )];
            let mut engine = Engine::new(game, &registry);
            move_in_scenario(&mut engine, &registry, 8);
            assert_overflow_memory(&engine, owner, 7, &[]);
            assert_eq!(
                engine.game().players[1 - owner].battle[0].stack(),
                vec!["EX10-023".to_string(), IMMUNE_CONTROL.number.to_string()]
            );
        }
    }

    #[test]
    fn two_ace_copies_pay_twice_while_an_ordinary_card_pays_nothing() {
        let registry = movement_registry();
        for owner in [0, 1] {
            let mut game = movement_game(owner, &["EX10-023", "EX10-023", "BT21-101"], &[]);
            game.memory = if owner == 0 { 10 } else { -10 };
            let mut engine = Engine::new(game, &registry);
            move_in_scenario(&mut engine, &registry, 0);
            assert_overflow_memory(&engine, owner, 0, &[5, 0]);
            let mut engine = Engine::new(movement_game(owner, &["ST1-03"], &[]), &registry);
            move_in_scenario(&mut engine, &registry, 0);
            assert_overflow_memory(&engine, owner, 7, &[]);
        }
    }
}
