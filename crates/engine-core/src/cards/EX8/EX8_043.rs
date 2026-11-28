//! EX8-043 MetalTyrannomon（メタルティラノモン） — Digimon / Green·Black / Lv.5 / DP 7000 / play 7 / Ultimate / Virus /
//!   [Cyborg]. (Rule) Trait: Has [Dinosaur] Type → [Cyborg]/[Dinosaur].
//! Digivolve: Green/Black Lv.4: Cost 4 (§4-24 two single-colour OR lines).
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.4 w/[Dinosaur] trait: Cost 3.
//! [Effect]
//!   [On Play] [When Digivolving] You may suspend 1 Digimon. Then, if this Digimon is suspended,
//!     ＜De-Digivolve 1＞ 1 of your opponent's Digimon and, until the end of your opponent's turn, their
//!     effects can't return this Digimon to hands or decks or affect it with ＜De-Digivolve＞ effects.
//!   (Rule) Trait: Has [Dinosaur] Type.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, trash
//!     their top security card.
//! [Security] (none)
//!
//! References: Q3928, Q3929, §14.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_043::DEDIGIVOLVE_PICK;
use crate::decision::prompt::catalog::ex8_043::SUSPEND_PICK;

/// `[On Play]`/`[When Digivolving]`: you may suspend 1 Digimon (either side); then, if THIS Digimon is
/// suspended, ＜De-Digivolve 1＞ 1 opponent Digimon AND grant self timed opponent-effect immunity.
fn on_play_suspend_then_dedigivolve(ctx: &Ctx) -> RunResult {
    // (1) optional "suspend 1 Digimon" — either side (Q3928).
    let cands = ctx.all_digimons(Filter::any_digimon());
    if !cands.is_empty()
        && let Some(iid) = ctx
            .pick_from_iids_prompt(cands, 0, 1, &SUSPEND_PICK)?
            .first()
            .cloned()
    {
        return Ok(Outcome::then_sequence(
            vec![Op::Suspend { iid }],
            |ctx, _applied| suspended_self_riders(ctx),
        ));
    }
    suspended_self_riders(ctx)
}

/// The "Then, if this Digimon is suspended" riders read the state after the optional suspend.
fn suspended_self_riders(ctx: &Ctx) -> RunResult {
    let suspended = ctx
        .self_iid
        .clone()
        .and_then(|me| ctx.game.instance(&me))
        .is_some_and(|i| i.suspended());
    if !suspended {
        return Ok(Outcome::Nothing);
    }
    let mut ops = Vec::new();
    // (a) ＜De-Digivolve 1＞ 1 opponent Digimon.
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)?
    {
        ops.push(Op::DeDigivolve {
            iid: target,
            max: 1,
        });
    }
    // (b) grant SELF the timed "their effects can't return this / ＜De-Digivolve＞ this" immunity.
    if let Some(me) = ctx.self_iid.clone() {
        let dur = until_their_turn_end(ctx);
        ops.push(Op::GrantImmunity {
            targets: vec![me.clone()],
            immunity: Immunity::ReturnByOpponentEffects,
            duration: dur.clone(),
        });
        ops.push(Op::GrantImmunity {
            targets: vec![me],
            immunity: Immunity::DeDigivolveByOpponentEffects,
            duration: dur,
        });
    }
    Ok(Outcome::Sequence(ops))
}

/// Inherited `[All Turns][Once Per Turn]`: when the carrier deletes an opponent's Digimon in battle
/// and survives, trash their top security card (Q3929: no fire on a same-timing double-KO — the
/// engine only fires `When::WhenWinningBattle` when the carrier survives).
fn inherited_win_battle(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: 1 - ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX8-043",
    name: "メタルティラノモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // §4-24: the printed Green/Black Lv.4 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Dinosaur] trait: Cost 3 (trait-scoped, no colour).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["恐竜型"],
            ..DigivolveReq::EMPTY
        },
    ],
    // (Rule) Trait: Has [Dinosaur] Type → the printed [Cyborg] plus [Dinosaur].
    traits: &[crate::TypeTrait::CYBORG],
    rule_traits: &["恐竜型"],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, trash their top security card.",
                "【お互いのターン】[ターンに1回]このデジモンがバトルで相手のデジモンを消滅させたとき、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】［每回合1次］此數碼寶貝在對戰中消滅對方的數碼寶貝時，從對方安全區最上面廢除1張卡片。",
                "【双方的回合】[每回合1次]当此数码宝贝通过战斗消灭对方的数码宝贝时，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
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
                "[On Play] [When Digivolving] You may suspend 1 Digimon. Then, if this Digimon is suspended, ＜De-Digivolve 1＞ 1 of your opponent's Digimon and, until the end of your opponent's turn, their effects can't return this Digimon to hands or decks or affect it with ＜De-Digivolve＞ effects.",
                "【登場時】【進化時】デジモン1体をレストできる。その後、このデジモンがレスト状態なら、相手のデジモン1体を≪退化1≫し、相手のターン終了まで、このデジモンは相手の効果で手札/デッキに戻らず、≪退化≫の効果を受けない。",
                "【登場時】【進化時】1隻數碼寶貝可以休息。之後，若此數碼寶貝為休息狀態，將對方1隻數碼寶貝《退化1》，在對方回合結束前，此數碼寶貝不會因對方的效果而放回手牌/卡組、也不受《退化》的效果影響。",
                "【登场时】【进化时】可以将1只数码宝贝转换为休息状态。此后，若此数码宝贝处于休息状态，则将对方的1只数码宝贝《退化1》，且直到对方的回合结束为止，此数码宝贝不会因对方的效果而放回到手牌/卡组，不受到《退化》效果的影响。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_suspend_then_dedigivolve(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_suspend_then_dedigivolve(ctx),
            },
        ),
        // [Inherited] [All Turns][Once Per Turn] win-battle → trash opponent top security (ST4-11 idiom).
        Effect::new(
            When::WhenWinningBattle,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_win_battle(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DINO4: CardDef = CardDef {
        number: "T-DINO4",
        name: "ダイナモン4",
        card_type: CardType::Digimon,
        colors: &[Color::Red], // off-colour Lv.4 → only the [Dinosaur] special line can match
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DINOSAUR],
        ..CardDef::EMPTY
    };
    // A Lv.4 foe with a Lv.3 under-card so ＜De-Digivolve 1＞ has something to trash.
    static FOE_UNDER: CardDef = CardDef {
        number: "T-FU3",
        name: "FoeUnder3",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE_TOP: CardDef = CardDef {
        number: "T-FT4",
        name: "FoeTop4",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A weak suspended foe for the inherited battle-win test.
    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SECOPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 7;
        g.next_iid = 60;
        g
    }

    // [On Play]: suspend SELF → ＜De-Digivolve 1＞ the foe (its top Lv.4 card trashed, dropping to Lv.3)
    // AND grant self the timed opponent-effect immunities.
    #[test]
    fn suspend_self_then_dedigivolve_and_grant_immunity() {
        let reg = Registry::new(vec![&CARD, &FOE_UNDER, &FOE_TOP]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX8-043".into()];
        // Foe: FoeTop4 over FoeUnder3 (iid 10) — ＜De-Digivolve 1＞ trashes the top, leaving Lv.3.
        g.players[1]
            .battle
            .push(inst(10, &["T-FU3", "T-FT4"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            guard += 1;
            assert!(guard < 40, "resume loop did not converge");
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    if options.contains(&60) {
                        e.answer_choice(Answer::Iids(vec![60])) // suspend SELF
                    } else {
                        e.answer_choice(Answer::Iids(vec![10])) // ＜De-Digivolve＞ the foe
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 60)
                .is_some_and(|i| i.suspended),
            "MetalTyrannomon suspended itself"
        );
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("foe alive");
        assert_eq!(
            foe.stack().len(),
            1,
            "＜De-Digivolve 1＞ trashed the top card (Lv.4 → Lv.3)"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 60)
            .expect("self alive");
        assert!(
            me.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Immune(Immunity::ReturnByOpponentEffects))),
            "granted return-immunity"
        );
        assert!(
            me.buffs().iter().any(|b| matches!(
                b.kind,
                BuffKind::Immune(Immunity::DeDigivolveByOpponentEffects)
            )),
            "granted ＜De-Digivolve＞-immunity"
        );
    }

    // Box coverage: effect[1] `[When Digivolving]` — the same suspend-then-＜De-Digivolve＞
    // body on the other trigger (the off-colour [Dinosaur] Lv.4 base matches only the trait line,
    // so no line choice is raised).
    #[test]
    fn when_digivolving_suspend_self_then_dedigivolve() {
        let reg = Registry::new(vec![&CARD, &DINO4, &FOE_UNDER, &FOE_TOP]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-DINO4"], false));
        g.players[0].hand = vec!["EX8-043".into()];
        g.players[0].deck = vec!["T-DINO4".into(); 2]; // §8-1-3 digivolve draw
        g.players[1]
            .battle
            .push(inst(10, &["T-FU3", "T-FT4"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Bool(true),     // yes, suspend 1 Digimon
                Answer::Iids(vec![1]),  // suspend SELF so the riders fire
                Answer::Iids(vec![10]), // ＜De-Digivolve 1＞ the foe
            ],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("self alive");
        assert!(me.suspended, "MetalTyrannomon suspended itself");
        assert!(
            me.buffs().iter().any(|b| matches!(
                b.kind,
                BuffKind::Immune(Immunity::DeDigivolveByOpponentEffects)
            )),
            "granted ＜De-Digivolve＞-immunity"
        );
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().len()),
            Some(1),
            "＜De-Digivolve 1＞ trashed the foe's top card"
        );
    }

    // REVERT-PROOF: if THIS Digimon is NOT suspended (we suspend the foe instead), neither rider fires.
    #[test]
    fn no_riders_when_self_not_suspended() {
        let reg = Registry::new(vec![&CARD, &FOE_UNDER, &FOE_TOP]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX8-043".into()];
        g.players[1]
            .battle
            .push(inst(10, &["T-FU3", "T-FT4"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            guard += 1;
            assert!(guard < 40, "resume loop did not converge");
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])), // suspend FOE
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("foe alive");
        assert_eq!(
            foe.stack().len(),
            2,
            "no ＜De-Digivolve＞ when self isn't suspended"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 60)
            .expect("self alive");
        assert!(
            !me.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Immune(_))),
            "no immunity when self isn't suspended"
        );
    }

    // A failed self-suspend leaves MetalTyrannomon active, so the conditional riders do not run.
    #[test]
    fn blocked_self_suspend_has_no_riders() {
        let reg = Registry::new(vec![&CARD, &DINO4, &FOE_UNDER, &FOE_TOP]);
        let mut g = base_game();
        let mut base = inst(1, &["T-DINO4"], false);
        base.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle.push(base);
        g.players[0].hand = vec!["EX8-043".into()];
        g.players[0].deck = vec!["T-DINO4".into(); 2];
        g.players[1]
            .battle
            .push(inst(10, &["T-FU3", "T-FT4"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Bool(true), Answer::Iids(vec![1])],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "the suspend restriction kept self active"
        );
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().len()),
            Some(2),
            "no ＜De-Digivolve＞ after the failed self-suspend"
        );
    }

    // The Then rider reads the current state, so an already-suspended self still gets it after No.
    #[test]
    fn already_suspended_self_gets_riders_after_declining_suspend() {
        let reg = Registry::new(vec![&CARD, &DINO4, &FOE_UNDER, &FOE_TOP]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-DINO4"], true));
        g.players[0].hand = vec!["EX8-043".into()];
        g.players[0].deck = vec!["T-DINO4".into(); 2];
        g.players[1]
            .battle
            .push(inst(10, &["T-FU3", "T-FT4"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![]), Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().len()),
            Some(1),
            "the already-suspended self enabled ＜De-Digivolve＞"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.buffs().iter().any(|b| matches!(
                    b.kind,
                    BuffKind::Immune(Immunity::DeDigivolveByOpponentEffects)
                ))),
            "the already-suspended self received its immunity"
        );
    }

    // Inherited [All Turns][Once Per Turn]: the carrier wins a battle → trash opponent's top security.
    #[test]
    fn inherited_win_battle_trashes_opponent_security() {
        let _reg = Registry::new(vec![&CARD, &FOE_TOP, &WEAK, &SECOPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // p0 attacker: MetalTyrannomon (inherited) under a bigger top so it wins & survives.
        g.players[0]
            .battle
            .push(inst(1, &["EX8-043", "T-FT4"], false)); // top 4000... need higher
        g.players[1].battle.push(inst(10, &["T-WEAK"], true)); // suspended 4000 target
        g.players[1].security = vec!["T-OPT".into(), "T-OPT".into()];
        // Give the attacker a real winning DP: replace the top with a higher-DP card.
        // (FoeTop4 is 4000 vs Weak 4000 = double-KO; use a 7000 top instead.)
        *g.players[0].battle[0].stack_mut() = vec!["EX8-043".into(), "T-BIG".into()];
        static BIG: CardDef = CardDef {
            number: "T-BIG",
            name: "Bigmon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BIG, &WEAK, &SECOPT]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "target deleted"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "carrier survives"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "inherited trigger trashed the top security card"
        );
    }
}
