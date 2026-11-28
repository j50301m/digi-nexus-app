//! BT11-073 Justimon: Accel Arm（ジャスティモン：アクセルアーム） — Black Digimon, Lv.6, DP 12000, play cost 12, Mega, [Cyborg], Vaccine.
//! Digivolve: Black Lv.5: Cost 4.  [Special Digivolution Condition] [Digivolve] 1 if name contains
//! [Justimon].
//! Effect: [When Digivolving] By returning 1 level 6 Digimon card without [Justimon: Accel Arm] in its
//!           name from this Digimon's digivolution cards to its owner's hand, this Digimon gains
//!           ＜Security Attack +1＞ and ＜Piercing＞ for the turn.
//!         [When Attacking] If you have a Tamer in play, this Digimon can digivolve into a Digimon
//!           card with [Justimon] in its name, other than [Justimon: Accel Arm], in your hand for a
//!           digivolution cost of 2, ignoring its digivolution requirements.
//! Inherited: (none)
//! Security: (none)
//!
//! - digivolve: the printed "Black Lv.5 cost 4" line + the special line "[Digivolve] 1 if name contains
//!   [Justimon]" → a §2-3-1-3 name-CONTAINS line (`name: Some("ジャスティモン")`, cost 1, no colour/level —
//!   any source whose name contains [Justimon] qualifies, alias-aware).
//!
//! References: §15-7.

use crate::card_query::catalog::bt11_073 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_073::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt11_073::DIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt11_073::RETURN_GATE;
use crate::decision::prompt::catalog::bt11_073::RETURN_PICK;

/// `[When Attacking]` digivolve target — 「手札の「ジャスティモン:アクセルアーム」以外の名称に
/// 「ジャスティモン」を含むデジモンカード」: the exclusion is a bare bracket (§2-3-1-2, the card
/// named [Justimon: Accel Arm]), the requirement a containment read (§2-3-1-3).
fn justimon_not_accel(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && query::PRINTED_1.matches(&d)
        && !query::PRINTED_2.matches(&d)
}

static WHEN_DIGIVOLVING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&RETURN_GATE),
    payment: CostPlan::One(CostPart::ReturnDigivolution {
        host: CostPlacementHost::This,
        accept: |d| {
            d.printed_card_type() == CardType::Digimon
                && d.printed_level().equal_to(6)
                && !query::PRINTED_3.matches(&d)
        },
        prompt: &RETURN_PICK,
        to_deck_bottom: false,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };

        Ok(Outcome::Sequence(vec![
            Op::GrantKeyword {
                targets: vec![me.clone()],
                keyword: Kw::SecurityAttack(1),
                duration: Duration::ThisTurn,
            },
            Op::GrantKeyword {
                targets: vec![me],
                keyword: Kw::Piercing,
                duration: Duration::ThisTurn,
            },
        ]))
    }),
});

fn when_attacking(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "If you have a Tamer in play" — a battle-area card whose top is a Tamer.
    let has_tamer = ctx
        .game
        .battle(p)
        .any(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()));
    if !has_tamer {
        return Ok(Outcome::Nothing);
    }
    // Candidate hand [Justimon] cards (≠[Justimon: Accel Arm]) — the digivolve targets (reqs ignored).
    let cands: Vec<(usize, CardId)> = ctx
        .effect_digivolve_candidates(
            &me,
            CardZone::Hand,
            &crate::effect_evolution::catalog::bt11_073::IGNORE_ALL.mode(),
            LineScope::PrintedRequirements,
            None,
            &|d| justimon_not_accel(d),
        )
        .into_iter()
        .map(|i| (i, ctx.game.own_hand()[i].clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&sel) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &DIGIVOLVE_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some((hand_index, _)) = cands.get(sel).cloned() else {
            return Ok(Outcome::Nothing);
        };
        // "for a digivolution cost of 2, ignoring its digivolution requirements" — the A7 fixed-cost,
        // ignore-reqs stack onto self.
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: me,
            hand_index,
            payment: Payment::Specified(2),
            requirements: crate::effect_evolution::catalog::bt11_073::IGNORE_ALL.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-073",
    name: "ジャスティモン：アクセルアーム",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 1 if name contains [Justimon] — name-CONTAINS,
        // any colour/level (the `name` field is §2-3-1-3 contains, alias-aware).
        DigivolveReq {
            cost: 1,
            name: Some("ジャスティモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] By returning 1 level 6 Digimon card without [Justimon: Accel Arm] in its name from this Digimon's digivolution cards to its owner's hand, this Digimon gains ＜Security Attack +1＞ and ＜Piercing＞ for the turn.",
                "【進化時】このデジモンの進化元から、名称に「ジャスティモン:アクセルアーム」以外のLv.6のデジモンカード1枚を手札に戻すことで、このターンの間、このデジモンは≪セキュリティアタック+1≫と≪貫通≫を得る。",
                "【進化時】從此數碼寶貝的進化元中，將1張名稱為「裁決獸:加速臂」以外Lv.6的數碼寶貝卡放回手牌，在這個回合，此數碼寶貝獲得《安全區攻擊+1》和《貫通》。",
                "【进化时】可从此数码宝贝的进化源中，将1张名称为“正义兽：加速武装”以外的Lv.6数码宝贝卡牌放回到手牌中，本回合中，此数码宝贝获得《安防攻击+1》和《贯通》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] If you have a Tamer in play, this Digimon can digivolve into a Digimon card with [Justimon] in its name, other than [Justimon: Accel Arm], in your hand for a digivolution cost of 2, ignoring its digivolution requirements.",
                "【アタック時】自分のテイマーがいるとき、このデジモンを手札の「ジャスティモン:アクセルアーム」以外の名称に「ジャスティモン」を含むデジモンカードに進化条件を無視して進化コスト2で進化できる。",
                "【攻擊時】場上存在我方馴獸師時，此數碼寶貝可無視進化條件耗費進化消耗值2進化為手牌中「裁決獸:加速臂」以外名稱包含「裁決獸」的數碼寶貝卡。",
                "【攻击时】当我方的场上存在驯兽师时，可以将此数码宝贝无视进化条件，支付2费用进化成手牌中“正义兽：加速武装”以外的名称中包含“正义兽”的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_DIGIVOLVING_STAGES,
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Justimon] Lv.6 source (so the name-contains digivolve line accepts it) — also a level-6
    // under-card after the digivolve (but it DOES contain [Justimon], not "Accel Arm", so it qualifies
    // as a returnable Lv.6 card here since it lacks "Justimon: Accel Arm").
    static JUSTIMON6: CardDef = CardDef {
        number: "T-J6",
        name: "ジャスティモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // A plain black Lv.5 (the printed line source).
    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "Source5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A hand [Justimon] (≠ Accel Arm) to digivolve into (When Attacking).
    static JUSTIMON_OTHER: CardDef = CardDef {
        number: "T-JO",
        name: "ジャスティモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn name_contains_digivolve_line() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("ジャスティモン") && r.cost == 1)
        );
    }

    // [When Digivolving]: return the Lv.6 [Justimon] under-card to hand → gain ＜Security Attack +1＞
    // and ＜Piercing＞ for the turn.
    #[test]
    fn when_digivolving_returns_lv6_grants_keywords() {
        let reg = Registry::new(vec![&CARD, &JUSTIMON6, &SRC5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 50;
        // A stack: [SRC5(lv5), JUSTIMON6(lv6)] — digivolve Accel Arm onto the Lv.6 [Justimon] top via the
        // name-contains line (cost 1). The Lv.6 [Justimon] becomes a returnable under-card.
        g.players[0].battle.push(inst(1, &["T-S5", "T-J6"]));
        g.players[0].hand = vec!["BT11-073".into()];
        g.players[0].deck = vec!["T-S5".into(), "T-S5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "gained ＜Security Attack +1＞"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Piercing),
            "gained ＜Piercing＞"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-J6"),
            "the Lv.6 [Justimon] returned to hand"
        );
    }

    // [When Attacking]: with a Tamer in play, digivolve into the hand [Justimon] (≠Accel Arm) for cost 2.
    #[test]
    fn when_attacking_digivolves_into_hand_justimon() {
        let reg = Registry::new(vec![&CARD, &SRC5, &TAMER, &JUSTIMON_OTHER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 50;
        // Accel Arm on the field (iid 1) over a Lv.5; a Tamer in play; a hand [Justimon]. Attack a
        // PLAYER so the [When Attacking] digivolve is observed without a Digimon-battle confound (the
        // proven BT10-041 pattern for the same `EffectDigivolveFromHand` `[When Attacking]` shape).
        g.players[0].battle.push(inst(1, &["T-S5", "BT11-073"]));
        g.players[0].battle.push(inst(2, &["T-TM"])); // Tamer
        g.players[0].hand = vec!["T-JO".into()];
        g.players[0].deck = vec!["T-S5".into(); 3]; // §8-1-3 draw filler
        g.players[1].security = vec!["T-FOE".into()]; // a security card to absorb the player attack
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // iid 1 digivolved into the hand [Justimon] (cost 2 paid; 10 → 8 minus the §8-1-3 economy).
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still in play");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("T-JO"),
            "digivolved into the hand [Justimon]"
        );
    }

    // [When Attacking]: no Tamer in play → the digivolve is not offered.
    #[test]
    fn when_attacking_no_tamer_no_digivolve() {
        let reg = Registry::new(vec![&CARD, &SRC5, &JUSTIMON_OTHER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S5", "BT11-073"]));
        g.players[0].hand = vec!["T-JO".into()];
        g.players[0].deck = vec!["T-S5".into(); 3];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        g.players[1].deck = vec!["T-FOE".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut saw_gate = false;
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                saw_gate = true;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            !saw_gate,
            "no Tamer → the [When Attacking] digivolve gate is skipped"
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still in play");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("BT11-073"),
            "no digivolve happened"
        );
    }
}
