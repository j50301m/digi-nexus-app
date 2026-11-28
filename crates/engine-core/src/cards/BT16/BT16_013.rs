//! BT16-013 Valkyrimon ACE（ヴァルキリモンACE） — digimon / red·yellow / Lv.6 / DP 12000 / play 7 / Mega / Free / [Warrior].
//! Digivolve: colors red·yellow; cost 4; level 5.
//! Effect: [特殊進化] 〔進化〕「シルフィーモン」:コスト3
//! ［手札］【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）【登場時】【進化時】ターン終了まで、相手のデジモン全てをDP-5000。【お互いのターン】[ターンに1回]セキュリティが減ったとき、DP8000以下の相手のデジモン1体を消滅させる。この効果で消滅しなかったなら、自分のターン終了まで、このデジモンは≪Sアタック+1≫を得る。
//! [特別ルール] ≪オーバーフロー《-4》≫（バトルエリアかカードの下から、それ以外の場所に送られる場合、メモリー-4）
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_013::DELETE_PICK;

/// "until the end of YOUR turn", from the controller's POV (the mirror of `until_their_turn_end`):
/// on your own turn → `ThisTurn`; on the opponent's turn → `UntilNextTurn` (ages to `ThisTurn` at the
/// transition into your turn, then expires at your turn's end). BT15-092 idiom.
fn until_your_turn_end(ctx: &Ctx) -> Duration {
    if ctx.game.turn() == ctx.controller {
        Duration::ThisTurn
    } else {
        Duration::UntilNextTurn
    }
}

fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("BT16-013");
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

/// `[On Play]`/`[When Digivolving]`: all opponent Digimon get -5000 DP for the turn.
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::AddTimedDigimonAura {
        max_level: None,
        suspended: None,
        controller: ctx.controller,
        dp: -5000,
        restriction: None,
        max_digivolution_cards: None,
        side: AuraSide::Opponent,
        duration: Duration::ThisTurn,
    }]))
}

/// `[All Turns][Once Per Turn]` (`When::WhenSecurityRemoved`, ANY stack): delete 1 opponent ≤8000 DP
/// Digimon; if it didn't delete, this Digimon gains ＜Security A. +1＞ until the end of your turn.
fn on_any_security_removed(ctx: &Ctx) -> RunResult {
    let Event::SecurityRemoved { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing); // "a security stack" — either player's (Q2606/Q2608)
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "delete 1 of your opponent's 8000 DP or lower Digimon" — MANDATORY when a target exists.
    let target = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(8000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PICK,
    )?;
    // "If this effect didn't delete, this Digimon gains ＜Security A. +1＞ until the end of your
    // turn." — read from the applied report (scoped to YOUR turn's end).
    delete_or_else(ctx, target, move |ctx| {
        Ok(Outcome::Sequence(vec![Op::GrantKeyword {
            targets: vec![me],
            keyword: Kw::SecurityAttack(1),
            duration: until_your_turn_end(ctx),
        }]))
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT16-013",
    name: "ヴァルキリモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow],
    attribute: Attribute::Free,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Silphymon]: Cost 3.
        DigivolveReq {
            cost: 3,
            name_exact: Some("シルフィーモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::WARRIOR],
    also_named: &["ヴァルキリモン"],
    properties: &[Property::BlastDigivolve, Property::Overflow(4)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "［手札］【カウンター】",
                "［手札］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without paying the cost.)",
                "［手札］【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手札］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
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
                "[On Play] [When Digivolving] All of your opponent's Digimon get -5000 DP for the turn.",
                "【登場時】【進化時】ターン終了まで、相手のデジモン全てをDP-5000。",
                "【登場時】【進化時】在回合結束前，對方全體數碼寶貝的DP值-5000。",
                "【登场时】【进化时】直到回合结束为止，对方所有数码宝贝的DP-5000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When a card is removed from a security stack, delete 1 of your opponent's 8000 DP or lower Digimon. If this effect didn't delete, this Digimon gains ＜Security A. +1＞ until the end of your turn.",
                "【お互いのターン】[ターンに1回]セキュリティが減ったとき、DP8000以下の相手のデジモン1体を消滅させる。この効果で消滅しなかったなら、自分のターン終了まで、このデジモンは≪Sアタック+1≫を得る。",
                "【雙方回合】［每回合1次］安全區卡片減少時，消滅對方1隻DP值8000以下的數碼寶貝。若以此效果沒有消滅數碼寶貝，在我方回合結束前，此數碼寶貝獲得《S攻擊+1》。",
                "【双方的回合】[每回合1次]当安防卡牌减少时，消灭对方1只DP不高于8000的数码宝贝。若通过此效果没有消灭，则直到我方的回合结束为止，此数码宝贝获得《安防攻击+1》效果。",
            ),
        },
    ],
    effects: &[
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
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_any_security_removed(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Red5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP_SMALL: CardDef = CardDef {
        number: "T-OS",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_BIG: CardDef = CardDef {
        number: "T-OB",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(14000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn icons_and_ace_alias() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-013"], false));
        assert!(crate::has_keyword(&g, &reg, 1, Property::BlastDigivolve));
        assert!(CARD.properties.contains(&Property::Overflow(4)));
        assert!(crate::test_name_is(&CARD, "ヴァルキリモン"));
        assert!(crate::test_name_is(&CARD, "ヴァルキリモンACE"));
    }

    // [When Digivolving]: all opponent Digimon get -5000 DP for the turn.
    #[test]
    fn digivolving_minus_5000_all_opponents() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP_SMALL, &OPP_BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC5"], false));
        g.players[0].hand = vec!["BT16-013".into()];
        g.players[0].deck = vec!["T-SRC5".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OS"], false)); // 6000 → 1000
        g.players[1].battle.push(inst(11, &["T-OB"], false)); // 14000 → 9000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 10), 1000, "6000 - 5000");
        assert_eq!(crate::effective_dp(c, &reg, 11), 9000, "14000 - 5000");
    }

    // [All Turns]: a card leaves p1's security (p0 attacks the player) → delete 1 opponent ≤8000 (the
    // 6000), leaving the 14000.
    #[test]
    fn security_removed_deletes_le_8000() {
        let reg = Registry::new(vec![&CARD, &OPP_SMALL, &OPP_BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-013"], false)); // Valkyrimon attacks
        g.players[1].security = vec![SecCard::down("T-OS".into())];
        g.players[1].battle.push(inst(10, &["T-OS"], false)); // 6000 (≤8000)
        g.players[1].battle.push(inst(11, &["T-OB"], false)); // 14000 (>8000)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        let mut saw_delete_pick = false;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options == vec![10] => {
                    saw_delete_pick = true;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            saw_delete_pick,
            "the ≤8000 delete pick was offered when p1's security was removed"
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 6000 opponent deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 14000 (>8000) survives"
        );
    }

    // [All Turns]: no ≤8000 target → "didn't delete" → Valkyrimon gains ＜Security A. +1＞ this turn.
    #[test]
    fn security_removed_no_target_grants_securityattack() {
        let reg = Registry::new(vec![&CARD, &OPP_SMALL, &OPP_BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-013"], false));
        // The revealed Security Digimon battles the 12000 attacker (§13-1-8-3); use a 6000 one so
        // Valkyrimon SURVIVES the security battle (Q2611: a deleted attacker can't gain the keyword).
        // The on-field opponent (iid 11, 14000) is the only field Digimon and is >8000 → no delete.
        g.players[1].security = vec![SecCard::down("T-OS".into())];
        g.players[1].battle.push(inst(11, &["T-OB"], false)); // 14000 only (no ≤8000)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        // The grant lands while the attack is mid-resolution; assert via the committed state's keyword.
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "no ≤8000 target → Valkyrimon gained ＜Security A. +1＞"
        );
    }

    // (Q1814's family): the only ≤8000 target can't be deleted by effects — the pick is
    // still mandatory, the deletion is prevented, and "this effect didn't delete" is read from the
    // applied report ⇒ Valkyrimon gains ＜Security A. +1＞.
    #[test]
    fn security_removed_grants_securityattack_when_the_only_target_is_deletion_immune() {
        static IMMUNE: CardDef = CardDef {
            number: "T-IMM",
            name: "Immunemon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(4),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::DeletionByEffects)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPP_SMALL, &IMMUNE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-013"], false));
        // As above: a 6000 security Digimon so Valkyrimon survives the security battle (Q2611).
        g.players[1].security = vec![SecCard::down("T-OS".into())];
        g.players[1].battle.push(inst(10, &["T-IMM"], false)); // 6000 ⇒ eligible, but immune
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        let mut saw_delete_pick = false;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options == vec![10] => {
                    saw_delete_pick = true;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            saw_delete_pick,
            "the delete pick is mandatory even though the target is immune"
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the immune target survives"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "the target was chosen but not deleted ⇒ ＜Security A. +1＞"
        );
    }

    // box0 {Hand}[Counter] ＜Blast Digivolve＞: while the opponent attacks the player, Valkyrimon
    // ACE blast-digivolves out of hand onto a matching source for free.
    #[test]
    fn hand_counter_blast_digivolves_a_source_for_free() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP_SMALL]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — the counter window belongs to p0
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC5"], false));
        g.players[0].hand = vec!["BT16-013".into()];
        g.players[0].security = vec![SecCard::down("T-SRC5".into())]; // 1 check → 1 window
        g.players[1].battle.push(inst(20, &["T-OS"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Player,
            },
            &[
                // §11-3-1: the counter window IS the declaration.
                Answer::Indices(vec![0]),
                Answer::Iids(vec![1]), // take the blast in the counter window
                // SecurityRemoved resolves before security battle: delete the attacker.
                Answer::Iids(vec![20]),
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
            Some("BT16-013"),
            "blast-digivolved onto the source"
        );
        assert_eq!(c.memory, -3, "＜Blast Digivolve＞ pays no cost");
        assert!(
            c.players[1].battle.is_empty(),
            "the removal effect deleted the attacker"
        );
        assert_eq!(c.players[1].trash, vec!["T-OS".to_string()]);
        assert!(c.players[0].security.is_empty());
        assert_eq!(c.players[0].trash, vec!["T-SRC5".to_string()]);
    }

    // box1 [On Play]: playing Valkyrimon ACE from hand also -5000 DP to all opponent Digimon.
    #[test]
    fn on_play_minus_5000_all_opponents() {
        let reg = Registry::new(vec![&CARD, &OPP_SMALL, &OPP_BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 7;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT16-013".into()];
        g.players[1].battle.push(inst(10, &["T-OS"], false)); // 6000 → 1000
        g.players[1].battle.push(inst(11, &["T-OB"], false)); // 14000 → 9000
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 10), 1000, "6000 - 5000");
        assert_eq!(crate::effective_dp(c, &reg, 11), 9000, "14000 - 5000");
    }
    #[test]
    fn empty_field_aura_covers_a_later_entrant_after_ace_leaves() {
        static DRIVER: CardDef = CardDef {
            number: "T-AURA89",
            name: "Aura driver",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(3),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::Delete {
                                iid: ctx.game.test_reference(1),
                            },
                            crate::OpData::PlayCardFromZone {
                                player: 1,
                                zone: Zone::Hand,
                                index: 0,
                                payment: Payment::WithoutPaying,
                                trigger_on_play: true,
                                then_grant: None,
                                enters_suspended: false,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP_BIG, &DRIVER]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle = vec![
            inst(1, &[SRC5.number], false),
            inst(2, &[DRIVER.number], false),
        ];
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].deck = vec![SRC5.number.into()];
        g.players[1].hand = vec![OPP_BIG.number.into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        assert!(
            e.game().players[0]
                .trash
                .iter()
                .any(|card| card.number() == &CARD.number.to_string())
        );
        let iid = e.game().players[1].battle[0].iid;
        assert_eq!(
            crate::effective_dp(e.game(), &reg, iid),
            9000,
            "the aura exists even though no opponent was present when it was created"
        );
        assert_eq!(e.game().memory, 2, "cost 4 and Overflow 4 both paid");
        let _ = e.act(Action::Pass);
        assert_eq!(e.game().turn, 1);
        assert_eq!(crate::effective_dp(e.game(), &reg, iid), 14000);
    }
}
