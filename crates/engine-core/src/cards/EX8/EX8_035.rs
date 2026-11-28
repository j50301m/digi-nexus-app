//! EX8-035 MarineAngemon（マリンエンジェモン） — Digimon / Yellow / Lv.6 / DP 9000 / play cost 9 / Mega / Vaccine /
//!   [Fairy]/[DS].
//! Digivolve: Yellow Lv.5: Cost 3.
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.5 w/[DS] trait: Cost 3.
//! [Effect]
//!   [Security] At the end of the battle, give 2 of your opponent's Digimon ＜Security A. -1＞ for the
//!     turn. Then, add this card to the hand.
//!   [All Turns] While you have 1 or more memory, none of your opponent's Digimon can activate
//!     [When Digivolving] effects.
//! [Inherited] (none — a Lv.6 Mega prints no inherited box)
//! Q&A:
//!   Q3915 — "1 or more memory" = the memory gauge is at 1 or further to the LEFT on YOUR side
//!           from the controller's point of view.
//!   Q3916-3920 — the restriction prevents [When Digivolving] activation, including activation
//!     forced by another card. A combined [When Digivolving][When Attacking] effect may still
//!     activate when attacking. Its activation cost cannot be paid while activation is prevented,
//!     and the prevented activation does not use an [X Per Turn] allowance.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_035::SECA_PICK;

/// `Scope::OpponentInstanceMatching` predicate: a field Digimon (an opponent Tamer counting as a
/// field Digimon is harmless — the aura restricts [When Digivolving] effects, which a Tamer never has).
fn opp_field_digimon(def: &FieldCard<'_>, _inst: CardInstanceRead<'_>) -> bool {
    def.is_digimon()
}

/// persistent[0] grant: while THIS controller has 1+ memory (Q3915), the recipient (an opponent field
/// Digimon, per the scope) can't activate [When Digivolving] effects. Reads only static `game.memory`
/// → recursion-safe.
fn cant_when_digivolving_while_memory_condition(pctx: &PersistentCtx) -> bool {
    memory_from(pctx.game, pctx.controller) >= 1
}

/// `[Security]` at the end of the battle: give 2 opponent Digimon ＜Security A. -1＞ for the turn,
/// then add this revealed card to the hand.
fn security_end_of_battle(ctx: &Ctx) -> RunResult {
    // "give 2" carries no "may": §15-1-5 mandatory, §1-3-2 as many as possible — forced at 2, fewer
    // only when fewer exist.
    let n = ctx.all_digimons(Filter::opponent_digimon()).len().min(2) as u8;
    let targets = ctx.pick_digimons_prompt(Filter::opponent_digimon(), n, n, &SECA_PICK)?;
    let mut ops: Vec<Op> = Vec::new();
    if !targets.is_empty() {
        ops.push(Op::GrantKeyword {
            targets,
            keyword: Kw::SecurityAttack(-1),
            duration: until_their_turn_end(ctx),
        });
    }
    // "Then, add this card to the hand." — always (the revealed security card → the defender's hand).
    ops.push(Op::ReturnThisSecurityCard);
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "EX8-035",
    name: "マリンエンジェモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(9000),
    play_cost: CardNumber::new(9),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[DS] trait: Cost 3 (no colour gate).
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["DS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::FAIRY, crate::TypeTrait::DS],
    effect_texts: &[EffectText {
        passive: &[],
        id: "security-box",
        registrations: &[0],
        section: EffectSection::Security,
        heading: Some(PromptText::new(
            "[Security]",
            "【セキュリティ】",
            "【安全區】",
            "【安防】",
        )),
        text: PromptText::new(
            "[Security] At the end of the battle, give 2 of your opponent's Digimon ＜Security A. -1＞ for the turn. Then, add this card to the hand.",
            "【セキュリティ】バトル終了時、ターン終了まで、相手のデジモン2体に≪Sアタック-1≫を与える。その後、このカードを手札に加える。",
            "【安全區】對戰結束時，在回合結束前，造成對方2隻數碼寶貝《S攻擊-1》。之後，將這張卡片加入手牌。",
            "【安防】当战斗结束时，直到回合结束为止，给与对方的2只数码宝贝《安防攻击-1》效果。此后，此卡牌加入手牌。",
        ),
    }],
    effects: &[Effect::new(
        When::SecurityEndOfBattle,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Security,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| security_end_of_battle(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::OpponentInstanceMatching(opp_field_digimon),
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: cant_when_digivolving_while_memory_condition,
            grants: &[Modifier::Restrict(Restriction::WhenDigivolvingEffects)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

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
    // A strong attacker so MarineAngemon (9000 SD) loses / wins the security battle either way and its
    // EOB effect still fires.
    static ATK: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Security]: p1's big attacker checks p0's lone security (MarineAngemon). The defender (p0) gives
    // 2 of p1's Digimon ＜Security A. -1＞, then MarineAngemon returns to p0's hand.
    #[test]
    fn security_gives_seca_then_returns_to_hand() {
        let reg = Registry::new(vec![&CARD, &ATK, &OPP]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-ATK"])); // the 12000 attacker (p1)
        g.players[1].battle.push(inst(2, &["T-OPP"])); // a second p1 Digimon (SecA-1 target)
        g.players[0].security = vec!["EX8-035".into()]; // p0's lone security = MarineAngemon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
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
                // The defender (p0) picks 2 of THEIR opponent = p1's Digimon (iids 1, 2).
                DecisionKind::ChooseDigimon { options, .. }
                    if options.contains(&1) || options.contains(&2) =>
                {
                    let picks: Vec<crate::Iid> =
                        [1, 2].into_iter().filter(|i| options.contains(i)).collect();
                    e.answer_choice(Answer::Iids(picks))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // MarineAngemon returned to p0's hand (not trashed).
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"EX8-035".to_string()),
            "MarineAngemon added to the defender's hand"
        );
        assert!(
            c.players[0].security.is_empty(),
            "the revealed card left the security stack"
        );
        // At least the surviving p1 Digimon (iid 2) gained ＜Security A. -1＞.
        assert!(
            c.players[1].battle.iter().any(|i| i
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Keyword(Kw::SecurityAttack(-1))))),
            "an opponent Digimon gained ＜Security A. -1＞"
        );
    }

    // [All Turns] memory-gated aura: while the controller has 1+ memory, an opponent Digimon can't
    // activate [When Digivolving] effects; at 0/negative memory it's free. Revert-proof for the `>= 1`
    // gate + the opponent scope.
    #[test]
    fn opponent_cant_when_digivolve_only_while_you_have_memory() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 1; // any turn — the aura is [All Turns]
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX8-035"]));
        g.players[1].battle.push(inst(2, &["T-OPP"]));
        // p0 has +2 memory (p0-signed, so memory_from(p0) = 2 >= 1) → opponent locked.
        g.memory = 2;
        assert!(
            crate::collect_modifiers(&g, &reg, 2)
                .contains(&Modifier::Restrict(Restriction::WhenDigivolvingEffects)),
            "opponent Digimon can't activate [When Digivolving] effects while you hold 1+ memory"
        );
        // Memory swings to the opponent's side (memory_from(p0) = -3 < 1) → the aura is off.
        g.memory = -3;
        assert!(
            !crate::collect_modifiers(&g, &reg, 2)
                .contains(&Modifier::Restrict(Restriction::WhenDigivolvingEffects)),
            "aura off when you have no memory"
        );
    }

    // The aura is OPPONENT-scoped: your OWN Digimon is never locked, even with memory.
    #[test]
    fn own_digimon_never_locked() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["EX8-035"]));
        g.players[0].battle.push(inst(2, &["T-OPP"])); // your OTHER Digimon
        assert!(
            !crate::collect_modifiers(&g, &reg, 2)
                .contains(&Modifier::Restrict(Restriction::WhenDigivolvingEffects)),
            "your own Digimon is not restricted (opponent-scoped aura)"
        );
    }
    #[test]
    fn aura_prevents_opponents_entry_trigger() {
        static BASE: CardDef = CardDef {
            number: "TEST-ENTRY-BASE",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(6),
            dp: CardNumber::new(6000),
            ..CardDef::EMPTY
        };
        static ENTRY: CardDef = CardDef {
            number: "TEST-ENTRY-DRAW",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(7),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(0),
            digivolve: &[DigivolveReq {
                colors: &[Color::White],
                level: Some(6),
                cost: 1,
                ..DigivolveReq::EMPTY
            }],
            effects: &[Effect::new(
                When::WhenDigivolving,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                            player: ctx.controller,
                            n: 2,
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BASE, &ENTRY]);
        for source in [true, false] {
            let mut g = Game::new();
            g.turn = 1;
            g.phase = Phase::Main;
            g.turn_count = 2;
            g.next_iid = 30;
            if source {
                g.players[0]
                    .battle
                    .push(Instance::new(1, vec![CARD.number.into()]));
            }
            g.players[1]
                .battle
                .push(Instance::new(2, vec![BASE.number.into()]));
            g.players[1].hand = vec![ENTRY.number.into()];
            for player in &mut g.players {
                player.deck = vec![BASE.number.into(); 5];
            }
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::Digivolve {
                    player: 1,
                    hand_idx: 0,
                    target: 2
                }),
                StepResult::Idle
            );
            assert_eq!(
                e.committed().players[1].hand.len(),
                1 + if source { 0 } else { 2 }
            );
        }
    }
}
