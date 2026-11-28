//! EX11-011 Dinomon（ダイナモン） — Digimon / Red·Green / Lv.6 / DP 13000 / play cost 13 / Mega / Vaccine /
//!   [Dinosaur]/[LIBERATOR].
//! Digivolve: Red/Green Lv.5: Cost 5 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.5 w/[Tyrannomon] in name or w/[Dinosaur] trait:
//!     Cost 4 (TWO special lines, both cost 4: one name-CONTAINS, one trait — no colour gate).
//! [Effect]
//!   ＜Security A. +1＞ ＜Fortitude＞
//!   [On Play] [When Digivolving] You may suspend 1 Digimon. Then, choose 1 of each player's Digimon
//!     with the highest play cost and delete all other Digimon.
//!   [Opponent's Turn] While this Digimon is suspended, all of your opponent's Digimon can only attack
//!     suspended Digimon.
//! [Inherited] (none)   [Security] (none)
//! Q&A:
//!   Q5796 — if there are only opponent's Digimon with NO play costs, you can't choose your opponent's
//!     Digimon, and all Digimon that can't be chosen are deleted. So a Digimon with no PRINTED play
//!     cost (e.g. a Token) is never a "highest play cost" keep candidate; it is an "other" and deleted.
//!   Q5797/Q5798/Q5799 — the `[Opponent's Turn]` restriction only constrains the attack-target CHOICE
//!     at DECLARATION (only suspended Digimon may be chosen); it can be dodged AFTER declaration by an
//!     attack-target-switch effect, and a Digimon that "isn't affected by effects" ignores it.
//!
//! Q5797–Q5799: the declaration restriction overrides permissions, respects immunity,
//! and leaves post-declaration target switches legal.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_011::KEEP_OPP;
use crate::decision::prompt::catalog::ex11_011::KEEP_YOURS;
use crate::decision::prompt::catalog::ex11_011::SUSPEND_PICK;

/// Among `filter`'s Digimon, keep 1 of those tied at the highest play cost (forced when a single
/// tie). `None` when NO candidate has a play cost — Q5796: with only cost-less Digimon "you can't
/// choose your opponent's Digimon", so every one of them is deleted as an "other". The existence
/// rule is the `filter_map` (ruling 56 / Q843: absence is outside the play-cost order, not 0).
fn keep_highest(
    ctx: &Ctx,
    filter: Filter,
    prompt: &PromptRef,
) -> Result<Option<Iid>, NeedDecision> {
    let ids: Vec<Iid> = ctx.all_digimons(filter);
    let max = CardNumber::highest(
        ids.iter()
            .map(|i| ctx.game.effective_play_cost(ctx.registry, i)),
    );
    if !max.exists() {
        return Ok(None);
    }
    let tied: Vec<Iid> = ids
        .into_iter()
        .filter(|i| ctx.game.effective_play_cost(ctx.registry, i) == max)
        .collect();
    match tied.as_slice() {
        [only] => Ok(Some(only.clone())),
        _ => Ok(ctx
            .pick_from_iids_prompt(tied, 1, 1, prompt)?
            .into_iter()
            .next()),
    }
}

/// `[On Play]`/`[When Digivolving]`: you may suspend 1 Digimon (either side); then, for each player,
/// keep 1 highest-play-cost Digimon and delete all other Digimon.
fn purge(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    let mut keep: Vec<Iid> = Vec::new();
    if let Some(iid) = keep_highest(ctx, Filter::your_digimon(), &KEEP_YOURS)? {
        keep.push(iid);
    }
    if let Some(iid) = keep_highest(ctx, Filter::opponent_digimon(), &KEEP_OPP)? {
        keep.push(iid);
    }
    let mut batch_targets = Vec::new();
    for iid in ctx.all_digimons(Filter::any_digimon()) {
        if !keep.contains(&iid) {
            batch_targets.push(iid);
        }
    }
    ops.extend(
        Simultaneous::Delete {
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

fn on_play_suspend_then_purge(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::any_digimon());
    let suspend = if !cands.is_empty() {
        ctx.pick_from_iids_prompt(cands, 0, 1, &SUSPEND_PICK)?
            .first()
            .cloned()
            .map(|iid| Op::Suspend { iid })
    } else {
        None
    };
    match suspend {
        Some(op) => Ok(Outcome::then_sequence(vec![op], |ctx, _| purge(ctx))),
        None => purge(ctx),
    }
}

pub static CARD: CardDef = CardDef {
    number: "EX11-011",
    name: "ダイナモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        // §4-24: the printed Red/Green Lv.5 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Tyrannomon] in name: Cost 4 (name-CONTAINS, no colour).
        DigivolveReq {
            level: Some(5),
            cost: 4,
            name: Some("ティラノモン"),
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Dinosaur] trait: Cost 4 (trait, no colour).
        DigivolveReq {
            level: Some(5),
            cost: 4,
            traits: &["恐竜型"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DINOSAUR, crate::TypeTrait::LIBERATOR],
    properties: &[Property::SecurityAttack(1), Property::Fortitude],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] You may suspend 1 Digimon. Then, choose 1 of each player's Digimon with the highest play cost and delete all other Digimon.",
            "【登場時】【進化時】デジモン1体をレストできる。その後、最も登場コストの高いお互いのデジモン1体ずつを選び、選んだデジモン以外のデジモン全てを消滅させる。",
            "【登場時】【進化時】可使1隻數碼寶貝休息。之後，選擇雙方登場消耗值最高的數碼寶貝各1隻，消滅全數選擇以外的數碼寶貝。",
            "【登场时】【进化时】可以将1只数码宝贝转换为休息状态。此后，选择双方各1只登场费用最高的数码宝贝，并消灭被选中数码宝贝以外的所有数码宝贝。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_suspend_then_purge(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_suspend_then_purge(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::OpponentInstanceMatching(|d, _| d.is_digimon()),
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: |pctx| {
                pctx.this_instance()
                    .is_some_and(|instance| instance.suspended())
            },
            grants: &[Modifier::Restrict(Restriction::OnlyAttackSuspended)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TYRANNO5: CardDef = CardDef {
        number: "T-TY5",
        name: "メタルティラノモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue], // off-colour Lv.5 → name-CONTAINS special line still matches
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static DINO5: CardDef = CardDef {
        number: "T-DN5",
        name: "Somedino",
        card_type: CardType::Digimon,
        colors: &[Color::Blue], // off-colour Lv.5 → [Dinosaur] trait special line matches
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::DINOSAUR],
        ..CardDef::EMPTY
    };
    static PLAIN5: CardDef = CardDef {
        number: "T-P5",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SMALL",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static NOCOST: CardDef = CardDef {
        number: "T-NOCOST",
        name: "NoCostToken",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        token: true,
        // play_cost: None (a cost-less Token, Q5796)
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![
            &CARD, &TYRANNO5, &DINO5, &PLAIN5, &BIG, &SMALL, &NOCOST, &FOE,
        ])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.next_iid = 40;
        g.players[0].deck = vec!["T-SMALL".into(); 4]; // §8-1-3 digivolve draw
        g
    }

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn special_lines_no_colour_gate() {
        assert!(crate::sim::digivolve_line_ok(
            &CARD.digivolve[2],
            &crate::LiveCard::loose(&TYRANNO5),
        ));
        assert!(crate::sim::digivolve_line_ok(
            &CARD.digivolve[3],
            &crate::LiveCard::loose(&DINO5),
        ));
        assert!(
            !crate::sim::digivolve_line_ok(&CARD.digivolve[2], &crate::LiveCard::loose(&PLAIN5))
                && !crate::sim::digivolve_line_ok(
                    &CARD.digivolve[3],
                    &crate::LiveCard::loose(&PLAIN5)
                ),
            "a plain Lv.5 satisfies neither special line"
        );
    }

    // [On Play]: decline the optional suspend, then keep each player's single highest-play-cost
    // Digimon and delete everything else. Q5796: the cost-less Token can never be the keep, so it
    // goes with the others.
    #[test]
    fn keeps_one_highest_per_player_deletes_rest() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 15; // play cost 13
        g.players[0].battle.push(inst(1, &["T-BIG"], false)); // cost 12
        g.players[0].battle.push(inst(2, &["T-SMALL"], false)); // cost 3
        g.players[0].hand = vec!["EX11-011".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // cost 5 — their highest
        g.players[1].battle.push(inst(11, &["T-NOCOST"], false)); // no printed cost
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![])],
        );
        let c = e.committed();
        let mine: Vec<&str> = c.players[0]
            .battle
            .iter()
            .filter_map(|i| i.stack_top().map(String::as_str))
            .collect();
        assert_eq!(
            mine,
            ["EX11-011"],
            "only Dinomon (cost 13, your highest) survives"
        );
        let theirs: Vec<&str> = c.players[1]
            .battle
            .iter()
            .filter_map(|i| i.stack_top().map(String::as_str))
            .collect();
        assert_eq!(
            theirs,
            ["T-FOE"],
            "their cost-5 Digimon is kept; the cost-less Token is an 'other' (Q5796)"
        );
        assert_eq!(c.memory, 15 - 13);
    }

    // Accepting the optional suspend suspends the chosen Digimon — including one that then survives
    // the purge as its side's highest.
    #[test]
    fn optional_suspend_lands_on_the_kept_opponent() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 15;
        g.players[0].hand = vec!["EX11-011".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Bool(true), Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the chosen Digimon was suspended and then kept"
        );
    }

    // A TIE at the highest play cost is a real choice: the loser of the pick is deleted with the rest.
    #[test]
    fn tie_at_highest_is_a_pick() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 15;
        g.players[0].hand = vec!["EX11-011".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // cost 5
        g.players[1].battle.push(inst(11, &["T-FOE"], false)); // cost 5 — tied
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![]), Answer::Iids(vec![11])],
        );
        let c = e.committed();
        let kept: Vec<crate::Iid> = c.players[1].battle.iter().map(|i| i.iid).collect();
        assert_eq!(kept, [11], "the chosen one of the tie survives");
    }

    // The same body on the [When Digivolving] side (the plain red Lv.5 line, cost 5).
    #[test]
    fn when_digivolving_keeps_highest_and_purges() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["T-P5"], false)); // the digivolve base
        g.players[0].battle.push(inst(2, &["T-SMALL"], false));
        g.players[0].hand = vec!["EX11-011".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        g.players[1].battle.push(inst(11, &["T-NOCOST"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![])],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .map(|i| i.iid)
                .collect::<Vec<_>>(),
            [1],
            "only the Dinomon stack survives on your side"
        );
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .map(|i| i.iid)
                .collect::<Vec<_>>(),
            [10],
        );
        assert_eq!(c.memory, 8 - 5, "the red Lv.5 line");
    }

    // effect[2] [Opponent's Turn]: while Dinomon is suspended, opponent Digimon get
    // OnlyAttackSuspended is live only while its source is suspended.
    #[test]
    fn opponent_cant_attack_players_while_dinomon_suspended() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's (player 1's) turn
        g.turn_count = 7;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-011"], true)); // Dinomon SUSPENDED
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // an opponent Digimon
        assert!(
            crate::collect_modifiers(&g, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::OnlyAttackSuspended)),
            "opponent Digimon can't attack players while Dinomon is suspended"
        );
        // Unsuspend Dinomon → the grant is gone (gate reads the source's suspended state).
        if let Some(d) = g.players[0].battle.iter_mut().find(|i| i.iid == 1) {
            d.suspended = false;
        }
        assert!(
            !crate::collect_modifiers(&g, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::OnlyAttackSuspended)),
            "no grant once Dinomon is no longer suspended"
        );
        // On the CONTROLLER's own turn the [Opponent's Turn] grant is off even when suspended.
        if let Some(d) = g.players[0].battle.iter_mut().find(|i| i.iid == 1) {
            d.suspended = true;
        }
        g.turn = 0;
        assert!(
            !crate::collect_modifiers(&g, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::OnlyAttackSuspended)),
            "the [Opponent's Turn] grant is inactive on the controller's own turn"
        );
    }
}
