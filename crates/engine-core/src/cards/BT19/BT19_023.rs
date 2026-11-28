//! BT19-023 Huankunmon（ファンクンモン） — Digimon / Blue / Lv.5 / DP 7000 / play cost 7 / Ultimate / Vaccine /
//!   [Aquatic].
//! Digivolve: Blue Lv.4: Cost 3.
//! [Effect]
//!   ＜Blocker＞ (This Digimon can block in the blocker timing.)
//!   [On Play] [When Digivolving] Until the end of your opponent's turn, 1 of your Digimon can't be
//!     deleted in battle.
//! [Inherited]
//!   [Your Turn] This Digimon's attack targets can't change.
//! [Security] (none)
//!
//! Rules: §11-2-7-2/3; Q2280/Q6081 prohibit block, Raid and effect-driven target changes.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_023::IMMUNITY_PICK;

fn grant_battle_immunity(ctx: &Ctx) -> RunResult {
    // "1 of your Digimon" — mandatory (self is always eligible once Huankunmon is in play).
    match ctx.pick_digimon_prompt(Filter::your_digimon(), false, &IMMUNITY_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::GrantImmunity {
            targets: vec![iid],
            immunity: Immunity::DeletionInBattle,
            duration: until_their_turn_end(ctx),
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT19-023",
    name: "ファンクンモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::AQUATIC],
    properties: &[Property::Blocker],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] Until the end of your opponent's turn, 1 of your Digimon can't be deleted in battle.",
            "【登場時】【進化時】相手のターン終了まで、自分のデジモン1体はバトルで消滅しない。",
            "【登場時】【進化時】在對方回合結束前，我方1隻數碼寶貝不會在對戰中消滅。",
            "【登场时】【进化时】直到对方的回合结束为止，我方的1只数码宝贝不会因战斗而被消灭。",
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
                run: |ctx| grant_battle_immunity(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| grant_battle_immunity(ctx),
            },
        ),
    ],
    // The printed `[Inherited] [Your Turn] This Digimon's attack target can't change`
    // box, in the one shared spelling (§11-2-7-2/3, Q6081 — bars EVERY switch, not just a block).
    persistent: &[INHERITED_YOUR_TURN_ATTACK_TARGET_LOCK],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC4: CardDef = CardDef {
        number: "T-SRC4",
        name: "Bluemon4",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static ALLY: CardDef = CardDef {
        number: "T-ALLY",
        name: "Allymon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    /// A ＜Raid＞ carrier for the end-to-end lock test: §16-23 would retarget the attack onto the
    /// opponent's highest-DP unsuspended Digimon, and Huankunmon's inherited box must refuse it.
    static RAID_TOP: CardDef = CardDef {
        number: "T-RAIDTOP",
        name: "Raidmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        properties: &[Property::Raid],
        ..CardDef::EMPTY
    };
    /// The opponent's ＜Raid＞ candidate — 3000 DP, so a landed retarget would delete it.
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    /// A vanilla Tamer as the defender's only security card: §13-1-8-2 trashes it with no battle
    /// and no decision, so "the attack reached the player" reads as an empty security stack.
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn printed_blocker() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT19-023"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "printed ＜Blocker＞"
        );
    }

    // [On Play]: choose an ally Digimon → it gains battle-deletion immunity until opp turn end.
    #[test]
    fn on_play_grants_battle_deletion_immunity() {
        let reg = Registry::new(vec![&CARD, &SRC4, &ALLY, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT19-023".into()];
        g.players[0].battle.push(inst(2, &["T-ALLY"]));
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 2)
                .contains(&Modifier::Immune(Immunity::DeletionInBattle)),
            "the chosen ally can't be deleted in battle"
        );
    }

    // effect[1] [When Digivolving]: same body, driven by a real digivolve action.
    #[test]
    fn when_digivolving_grants_battle_deletion_immunity() {
        let reg = Registry::new(vec![&CARD, &SRC4, &ALLY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SRC4"])); // Lv.4 blue digivolve source
        g.players[0].hand = vec!["BT19-023".into()];
        g.players[0].deck = vec!["T-SRC4".into()]; // §8-1-3 draw
        g.players[0].battle.push(inst(2, &["T-ALLY"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 2)
                .contains(&Modifier::Immune(Immunity::DeletionInBattle)),
            "the chosen ally can't be deleted in battle (via [When Digivolving])"
        );
    }

    // Inherited [Your Turn]: while Huankunmon is a digivolution card, the carrier's attack target
    // can't change — on the controller's turn only.
    #[test]
    fn inherited_attack_target_lock_only_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.turn = 0; // controller's (p0's) turn
        g.players[0].battle.push(inst(1, &["BT19-023", "T-TOP"]));
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::AttackTargetChange)),
            "[Your Turn] the §11-2-7-2/3 attack-target lock is live"
        );
        g.turn = 1; // opponent's turn → [Your Turn] is inactive
        assert!(
            !crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::AttackTargetChange)),
            "inactive on the opponent's turn"
        );
    }

    // End-to-end (Q6081): the inherited lock reaches the engine's single switch choke. The carrier
    // has ＜Raid＞, so §16-23 offers the retarget — and the lock refuses it, leaving the attack on
    // the player. Point this box back at `Restriction::Unblockable` and the retarget lands
    // (＜Unblockable＞ only bars the §12-1-1 block), deleting T-OPP instead of checking security.
    #[test]
    fn inherited_lock_refuses_the_raid_retarget() {
        let reg = Registry::new(vec![&CARD, &RAID_TOP, &OPP, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT19-023", "T-RAIDTOP"]));
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().map(|d| d.kind.selection_kind().clone());
            r = match kind {
                // Take the ＜Raid＞ offer — the refusal must come from the lock, not from declining.
                Some(DecisionKind::ChooseDigimon { .. }) => e.answer_choice(Answer::Iids(vec![10])),
                Some(DecisionKind::ChoosePendingEffect { options }) => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ＜Raid＞ candidate was never battled — the target never moved"
        );
        assert!(
            c.players[1].security.is_empty(),
            "the attack resolved against the player (its security was checked)"
        );
    }
}
