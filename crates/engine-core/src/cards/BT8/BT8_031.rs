//! BT8-031 FrosVelgrmon（フロスベルグモン） — Blue Digimon, Lv.6, DP 12000, play cost 11, Mega, [Giant Bird], Virus.
//! Digivolve: Blue Lv.5: Cost 4.
//! Effect: [When Digivolving] Trash the top digivolution card of 1 of your opponent's Digimon.
//!         Then, return 1 of your opponent's Digimon with no digivolution cards to its owner's hand.
//!         [Opponent's Turn] All of your opponent's Digimon gain "[When Attacking] Trash the bottom
//!         digivolution card of this Digimon."
//! Inherited: (none)
//! Security: (none)
//!
//! References: §1-3-2, §15-13, §15-8-3-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_031::BOUNCE_PROMPT;
use crate::decision::prompt::catalog::bt8_031::TRASH_PROMPT;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    // Clause 1: trash the TOP digivolution card of 1 opponent Digimon (any; bare = no-op).
    let Some(t) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TRASH_PROMPT)? else {
        // No opponent Digimon at all ⇒ clause 2 has no candidate either.
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::TrashTopDigivolution { iid: t, count: 1 }],
        |ctx, _applied| bounce_one_bare(ctx),
    ))
}

/// Clause 2 ("Then"): return 1 opponent Digimon with NO digivolution cards — read on the board as
/// it stands when this step resolves — to its owner's hand.
fn bounce_one_bare(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::opponent_digimon().max_digivolution_cards(0));
    Ok(
        match ctx
            .pick_from_iids_prompt(cands, 1, 1, &BOUNCE_PROMPT)?
            .first()
        {
            Some(b) => Outcome::Sequence(vec![Op::ReturnToHand { iid: b.clone() }]),
            None => Outcome::Nothing,
        },
    )
}

// M6 GRANTED body: "[When Attacking] Trash the bottom digivolution card of this Digimon." The
// recipient (the attacking opponent Digimon) is `ctx.self_iid`; trash ITS own bottom dig card.
fn granted_trash_own_bottom(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::TrashBottomDigivolution {
        iid: me,
        count: Declared::Fixed(1),
    }]))
}

/// "All of your opponent's Digimon" — the board-grant recipient predicate.
///
/// Asked of the recipient AS IT STANDS. §4-3 / Q2228/Q2229 — a Tamer the board treats as
/// a Digimon IS a Digimon while staying a Tamer (BT12-092's family), and "all of your opponent's
/// Digimon" reaches it. `crate::is_field_digimon` is generic over the carrier, so this is the
/// concrete live-carrier spelling the field's fn-pointer type needs.
fn is_field_digimon_now(d: &FieldCard<'_>) -> bool {
    d.is_digimon()
}

pub static CARD: CardDef = CardDef {
    number: "BT8-031",
    name: "フロスベルグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(11),
    form: Form::Mega,
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
        cost: 4,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::GIANT_BIRD],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Trash the top digivolution card of 1 of your opponent's Digimon. Then, return 1 of your opponent's Digimon with no digivolution cards to its owner's hand.",
                "【進化時】相手のデジモン1体の進化元を、上から1枚破棄する。その後、進化元を持たない相手のデジモン1体を手札に戻す。",
                "【進化時】從最上面開始廢除對方1隻數碼寶貝的進化元卡1張。之後，將對方1隻未持有進化元的數碼寶貝放回手牌。",
                "【进化时】丢弃对方1只数码宝贝最上方的1张进化源。此后，将对方1只没有进化源的数码宝贝放回到其手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[1],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] Trash the bottom digivolution card of this Digimon.",
                "【アタック時】このデジモンの進化元を、下から1枚破棄する。",
                "【攻擊時】從最下面廢除此數碼寶貝的進化元卡1張。",
                "【攻击时】丢弃此数码宝贝最下方的1张进化源。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_trash_own_bottom(ctx),
            },
        ),
    ],
    granted_board_effects: &[BoardEffectGrant {
        active_at: ActiveAt::Top,
        turn: TurnScope::OpponentTurn, // "[Opponent's Turn]" — live only on the opponent's turn
        side: GrantSide::Opponents,    // "all of YOUR OPPONENT'S Digimon"
        recipient: is_field_digimon_now,
        grant_effect_idx: 1, // the granted [When Attacking] body above
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE5: CardDef = CardDef {
        number: "T-B5",
        name: "Blue5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // An opponent Lv.4 over a Lv.3 (1 digivolution card → trashing it bares the top).
    static OPP4: CardDef = CardDef {
        number: "T-O4",
        name: "Oppfour",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-O3",
        name: "Oppthree",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn when_digivolving_trashes_top_then_bounces_bared_target() {
        // Digivolve a blue Lv.5 into FrosVelgrmon. The opponent's Lv.4 (1 under-card) loses its top
        // dig card → bare → then returned to hand.
        let reg = Registry::new(vec![&CARD, &BLUE5, &OPP4, &OPP3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.players[0].battle.push(stack_of(1, &["T-B5"])); // blue Lv.5 source
        g.players[0].hand = vec!["BT8-031".into()];
        g.players[0].deck = vec!["T-B5".into()]; // §8-1-3 draw
        g.players[1].battle.push(stack_of(2, &["T-O3", "T-O4"])); // Lv.4 over 1 under-card
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![2])); // both picks target the Lv.4
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "bared target bounced to hand"
        );
        assert!(
            c.players[1]
                .hand
                .iter()
                .any(|card| card.number() == &"T-O4".to_string())
        );
    }

    // The clause-1 trash is BLOCKED (the target's stacked cards can't be trashed by the
    // opponent's effects — BT21-060 / Q4563), so the target still has its under-card when clause
    // 2 resolves. The continuation reads the real board: the shielded Lv.4 is NOT offered as a
    // "no digivolution cards" bounce candidate; only the genuinely bare Digimon is.
    #[test]
    fn blocked_trash_leaves_the_target_out_of_the_bounce_pool() {
        let reg = Registry::new(vec![&CARD, &BLUE5, &OPP4, &OPP3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.players[0].battle.push(stack_of(1, &["T-B5"]));
        g.players[0].hand = vec!["BT8-031".into()];
        g.players[0].deck = vec!["T-B5".into()];
        let mut shielded = stack_of(2, &["T-O3", "T-O4"]); // Lv.4 over 1 under-card
        shielded.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DigivolutionTrashByEffects),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(shielded);
        g.players[1].battle.push(stack_of(3, &["T-O3"])); // genuinely bare
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut bounce_options = None;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2])) // clause 1: trash the shielded Lv.4's card
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    bounce_options = Some(options.clone());
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let shielded = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the shielded Lv.4 stays on the field");
        assert_eq!(
            shielded.stack().len(),
            2,
            "the trash was blocked — the under-card is still there"
        );
        assert_eq!(
            bounce_options,
            Some(vec![3]),
            "only the genuinely bare Digimon is offered for the bounce"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 3),
            "the bare Digimon was returned to hand"
        );
        assert!(
            c.players[1]
                .hand
                .iter()
                .any(|card| card.number() == &"T-O3".to_string())
        );
    }

    #[test]
    fn opponent_turn_grant_trashes_attacker_own_bottom() {
        // On the OPPONENT's turn, the opponent's Digimon (a Lv.4 over a Lv.3) attacks; the granted
        // box trashes its OWN bottom digivolution card.
        let reg = Registry::new(vec![&CARD, &BLUE5, &OPP4, &OPP3]);
        let mut g = Game::new();
        g.turn = 1; // the OPPONENT's turn (FrosVelgrmon is p0; the attacker is p1)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3; // memory on p1's side
        // FrosVelgrmon on p0's board (top) — its grant is live on p1's turn.
        g.players[0].battle.push(stack_of(1, &["BT8-031"]));
        let mut atk = stack_of(2, &["T-O3", "T-O4"]); // p1 attacker, 1 dig card under the top
        atk.entered_turn = 0; // can attack this turn
        g.players[1].battle.push(atk);
        // Empty defender security: a player attack with no security stack means no §13 Security
        // Digimon battle, so the attacker survives for us to inspect its (granted) self-trash.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            // The only pause is the granted box's auto-target (single bottom card → no pick),
            // but resolve any defensively.
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        let atk = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("attacker survives");
        assert_eq!(
            atk.stack(),
            vec!["T-O4".to_string()],
            "attacker's own bottom dig card trashed"
        );
        assert!(
            c.players[1]
                .trash
                .iter()
                .any(|card| card.number() == &"T-O3".to_string())
        );
    }

    #[test]
    fn grant_inactive_on_your_own_turn() {
        // On YOUR turn the [Opponent's Turn] grant is NOT live — your own attacker keeps its dig card.
        let reg = Registry::new(vec![&CARD, &BLUE5, &OPP4, &OPP3]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn; FrosVelgrmon is p1, attacker is p1's own — grant is OpponentTurn-only
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.players[1].battle.push(stack_of(1, &["BT8-031"])); // FrosVelgrmon is p1's
        let mut atk = stack_of(2, &["T-O3", "T-O4"]); // p1's own attacker
        atk.entered_turn = 0;
        g.players[1].battle.push(atk);
        // Empty defender security so the attacker survives (no §13 Security Digimon battle) — then
        // its still-2-card stack proves the grant didn't fire (not that it died in a security battle).
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        let atk = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("attacker survives");
        // Still 2 cards — the grant (opponent-side, opponent-turn) does not apply to p1's own attack.
        assert_eq!(
            atk.stack().len(),
            2,
            "no grant on your own turn / your own Digimon"
        );
    }

    // "all of your opponent's Digimon" is a question about what each instance IS RIGHT
    // NOW. §4-3 / Q2228/Q2229 — a Tamer an effect treats as a Digimon IS a Digimon (while staying a
    // Tamer), so the `[Opponent's Turn]` grant lands on it and its attack trashes its own bottom
    // digivolution card. Before the recipient predicate read the board it saw only the printed
    // `CardType::Tamer` and the grant skipped the attacker entirely.
    //
    // Revert proof: make the recipient's carrier its print in `Sim::collect_board_granted_responders`
    // — `let matches_recipient = rec.stack_top().and_then(|c| self.registry.get(c))
    //        .is_some_and(|d| (grant.recipient)(&crate::LiveCard::loose(d)));`
    // — and this test goes red (the treated Tamer is a printed Tamer, so nothing is trashed).
    #[test]
    fn grant_reaches_a_tamer_the_board_treats_as_a_digimon() {
        static TAMER: CardDef = CardDef {
            number: "T-TAM31",
            name: "Tamermon",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static UNDER: CardDef = CardDef {
            number: "T-UND31",
            name: "Undermon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TAMER, &UNDER]);
        let mut g = Game::new();
        g.turn = 1; // the granter's OPPONENT's turn — the [Opponent's Turn] grant is live
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3; // memory on the attacking player's side, so the turn isn't ending (§16-16)
        g.next_iid = 50;
        g.players[0].battle.push(stack_of(1, &["BT8-031"])); // the granter
        g.players[0].security = vec!["T-TAM31".into()]; // a Tamer in security: no battle
        let mut attacker = stack_of(2, &["T-UND31", "T-TAM31"]); // Tamer over 1 stored card
        attacker.buffs_mut().push(Buff::rule(
            BuffKind::TreatTamerAsDigimon { dp: 3000 },
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(attacker);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .trash
                .iter()
                .any(|card| card.number() == &"T-UND31".to_string()),
            "the granted [When Attacking] trashed the treated Tamer's bottom digivolution card"
        );
    }
}
