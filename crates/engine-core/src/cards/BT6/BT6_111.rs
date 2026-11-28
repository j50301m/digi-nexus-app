//! BT6-111 Alphamon（アルファモン） — Black Digimon, Lv.6, DP 11000, play cost 13, Mega, [Holy Warrior]/[Royal
//!         Knight]/[X-Antibody], Vaccine.
//! Digivolve: cost 3 from a Lv.5 Black.
//! Effect: [Security] At the end of the battle, add this card to your hand. Then, if a Digimon with
//!           [Royal Knight] or [X-Antibody] in its type is in play, up to 12 of your opponent's
//!           Digimon can't attack players for the turn.
//!         [When Attacking] You may pay up to 5 memory. If you do, this Digimon gets +1000 DP for the
//!           turn for each memory paid.
//!         [End of Attack] Gain 2 memory.
//! Inherited: (none)
//! Security: (the [Security] effect above; the oracle prints it in the main box)
//!
//! References: Q1495, Q1498, Q1499, §13-1-8-3, §13-1-8-4, §14, §14-2-3.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_111::PAY_PROMPT;
use crate::decision::prompt::catalog::bt6_111::RESTRICT_PICK;

fn royal_knight_or_x(def: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt6_111::TRAIT_EXACT_1.matches(&def)
        || crate::card_query::catalog::bt6_111::TRAIT_EXACT_2.matches(&def)
}

/// Whether ANY field Digimon on EITHER side has [Royal Knight] or [X-Antibody] (top OR a
/// digivolution card — §4-3-3 inherited traits don't apply to "in its type", which reads the
/// active top; "a Digimon … in play" = the field Digimon's current top card's type).
fn any_rk_or_x_in_play(ctx: &Ctx) -> bool {
    ctx.all_digimons(Filter::any_digimon())
        .into_iter()
        .any(|iid| top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| royal_knight_or_x(&d)))
}

fn security(_ctx: &Ctx) -> RunResult {
    // "add this card to your hand" — always (the `[Security]` half that consumes the revealed card).
    Ok(Outcome::then_sequence(
        vec![Op::ReturnThisSecurityCard],
        |ctx, _| restrict_after_return(ctx),
    ))
}

fn restrict_after_return(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // "Then, if a Digimon with [Royal Knight] or [X-Antibody] in its type is in play, up to 12 of
    // your opponent's Digimon can't attack players for the turn." (Q1498: a snapshot of the Digimon
    // in play at activation — per-iid buffs ARE that snapshot.)
    if any_rk_or_x_in_play(ctx) {
        let targets =
            ctx.pick_digimons_prompt(Filter::opponent_digimon(), 0, 12, &RESTRICT_PICK)?;
        {
            let batch_targets = targets;
            ops.extend(
                Simultaneous::Restrict {
                    targets: batch_targets.clone(),
                    restriction: Restriction::AttackPlayers,
                    duration: Duration::ThisTurn,
                }
                .into_ops(),
            );
        }
    }
    Ok(Outcome::Sequence(ops))
}

static WHEN_ATTACKING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.self_iid.clone().is_some(),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Required,
        payment: CostPlan::One(CostPart::PayMemoryUpTo {
            max: 5,
            prompt: &PAY_PROMPT,
        }),
        benefit: &EffectStage::Process(|ctx, input| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            let Some(paid) = input.paid() else {
                return Ok(Outcome::Nothing);
            };
            let applied = paid.applied();
            Ok(Outcome::Sequence(vec![Op::ModifyDp {
                iid: me,
                delta: 1000 * applied.count(0) as i32, // +1000 DP per actual memory paid
                duration: Duration::ThisTurn,
            }]))
        }),
    }),
};

fn end_of_attack(ctx: &Ctx) -> RunResult {
    // Q1499: the engine only fires `[End of Attack]` while the attacker is on the field, so a
    // battle-deleted Alphamon never reaches here — gain 2 memory unconditionally.
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 2,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-111",
    name: "アルファモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(13),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
        crate::TypeTrait::X_ANTIBODY,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Attack]",
                "【アタック終了時】",
                "【攻擊結束時】",
                "【攻击结束时】",
            )),
            text: PromptText::new(
                "[End of Attack] Gain 2 memory.",
                "【アタック終了時】メモリーを+2する。",
                "【攻擊結束時】記憶體+2。",
                "【攻击结束时】内存值+2。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] You may pay up to 5 memory. If you do, this Digimon gets +1000 DP for the turn for each memory paid.",
                "【アタック時】コストを5まで支払うことで、このターンの間、この効果で支払ったコスト1ごとに、このデジモンのDPを+1000する。",
                "【攻擊時】至多耗費消耗值5，在這個回合，以此效果每耗費1消耗值，此數碼寶貝的DP值+1000。",
                "【攻击时】可支付最多5费用，本回合中，通过此效果每支付1费用，此数码宝贝的DP+1000。",
            ),
        },
        EffectText {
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
                "[Security] At the end of the battle, add this card to your hand. Then, if a Digimon with [Royal Knight] or [X-Antibody] in its type is in play, up to 12 of your opponent's Digimon can't attack players for the turn.",
                "【セキュリティ】バトル終了時、このカードを手札に加える。その後、特徴に「ロイヤルナイツ」か「X抗体」を持つ自分か相手のデジモンがいるとき、このターンの間、相手のデジモン12体まではプレイヤーにアタックできない。",
                "【安全區】對戰結束時，將這張卡片加入手牌。之後，場上存在我方或對方擁有「皇家騎士」或「X抗體」特徵的數碼寶貝時，在這個回合，對方至多12隻數碼寶貝無法攻擊玩家。",
                "【安防】当战斗结束时，此卡牌加入手牌。此后，当我方或对方场上存在拥有“皇家骑士”或“X抗体”特征的数码宝贝时，本回合中，对方的最多12只数码宝贝无法攻击玩家。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::SecurityEndOfBattle,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security(ctx),
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_ATTACKING_STAGES,
            },
        ),
        Effect::new(
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_attack(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static RK: CardDef = CardDef {
        number: "T-RK",
        name: "ナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Attacking]: pay 3 memory → +3000 DP this turn (11000 → 14000).
    #[test]
    fn when_attacking_pays_memory_for_dp() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["BT6-111"]));
        g.players[1].security = vec!["T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut paid = false;
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseNumber { .. } => {
                    paid = true;
                    e.answer_choice(Answer::Number(3))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(paid, "the pay-up-to-5 number choice was offered");
        let c = e.committed();
        // Memory: started 5, paid 3 (−3, toward p0 = +? — p0-signed: p0 loses 3 → −3), then [End of
        // Attack] gains 2 → net 5 − 3 + 2 = 4.
        assert_eq!(c.memory, 4, "paid 3, then [End of Attack] gained 2");
    }

    // [Security] (M7): Alphamon (11000) FIRST fights its §13-1-8-3 Security-Digimon battle and deletes
    // the 9000 attacker (iid 1); THEN at the end of the battle it returns to hand and — a Royal Knight
    // (iid 2) is in play — restricts the SURVIVING opponent Digimon from attacking players this turn.
    #[test]
    fn security_returns_and_restricts_opponent() {
        let reg = Registry::new(vec![&CARD, &RK, &OPP]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks; p0's security resolves
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.players[1].battle.push(stack_of(1, &["T-OPP"])); // p1 attacker (9000) — dies to Alphamon's 11000
        g.players[1].battle.push(stack_of(2, &["T-RK"])); // a Royal Knight in play (enables the restrict)
        g.players[0].security = vec!["BT6-111".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // restrict the resolver's (p0's) OPPONENT = p1's SURVIVING Digimon (iid 2; iid 1 was
                // deleted by Alphamon's security battle, so it is no longer an option).
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    assert!(e.game().players[0].hand.iter().any(|c| c == CARD.number));
                    assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 1));
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        // M7: the security battle happened — the 9000 attacker was deleted by Alphamon's 11000 DP.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 1),
            "the attacker died to Alphamon's §13-1-8-3 security battle (M7 — battle runs before the effect)"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT6-111"),
            "Alphamon added to hand at the end of the battle"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 2)
                .contains(&Modifier::Restrict(Restriction::AttackPlayers)),
            "the surviving opponent Digimon can't attack players this turn"
        );
    }

    // [Security] (M7): with NO Royal Knight / X-Antibody in play, the restrict half does not fire — but
    // Alphamon still fights its security battle (deleting the 9000 attacker) and returns to hand.
    #[test]
    fn security_no_rk_skips_restrict() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &OPP]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.players[1].battle.push(stack_of(1, &["T-OPP"])); // attacker (9000) — no RK/X trait
        g.players[1].battle.push(stack_of(2, &["T-PLAIN"]));
        g.players[0].security = vec!["BT6-111".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 1),
            "the attacker died to Alphamon's security battle"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT6-111"),
            "still added to hand"
        );
        assert!(
            !crate::collect_modifiers(c, &reg, 2)
                .contains(&Modifier::Restrict(Restriction::AttackPlayers)),
            "no RK/X in play → no restriction on the surviving opponent Digimon"
        );
    }

    // digivolve smoke: a Black Lv.5 digivolves into Alphamon for cost 3.
    #[test]
    fn digivolves_from_black_lv5() {
        let reg = Registry::new(vec![&CARD, &LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(1, &["T-LV5"]));
        g.players[0].hand = vec!["BT6-111".into()];
        g.players[0].deck = vec!["T-LV5".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        // digivolve has no [When Digivolving] effect here, so it resolves immediately.
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT6-111")),
            "Alphamon is now the active Digimon"
        );
        assert_eq!(c.memory, 10 - 3, "paid the digivolve cost 3");
    }
}
