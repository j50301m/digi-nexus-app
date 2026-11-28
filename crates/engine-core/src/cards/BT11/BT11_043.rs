//! BT11-043 KingSukamon（スカモン大王） — Yellow/Black Digimon, Lv.5, DP 6000, play cost 7, Ultimate, [Mutant], Virus.
//! Digivolve: Yellow/Black Lv.4: Cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve] 3 from Lv.4 w/[Sukamon] in name
//!         [On Play][When Digivolving] If your opponent has 16 or more cards in their trash, or you
//!           have 3 or more cards with [Sukamon] in their names in your trash, change 1 of your
//!           opponent's Digimon into a white Digimon with 3000 DP and an original name of [Sukamon]
//!           until the end of your opponent's turn.
//!         [When Attacking] For each other Digimon with [Sukamon] in its name in play, this Digimon
//!           gains ＜Security Attack +1＞ for the turn.
//! Inherited: [All Turns] When this Digimon would be deleted, by deleting 1 other Digimon with
//!           [Sukamon] in its name, prevent that deletion.
//! Security: (none)

use crate::card_query::catalog::bt11_043 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_043::DELETE_COST_PICK;
use crate::decision::prompt::catalog::bt11_043::OVERRIDE_PICK;
use crate::decision::prompt::catalog::bt11_043::PREVENT_GATE;

/// The §15-3 condition: the opponent has ≥16 cards in trash, OR the controller has ≥3 cards with
/// [Sukamon] in their names in their own trash.
fn condition_met(ctx: &Ctx) -> bool {
    let opp = 1 - ctx.controller;
    let opp_trash = ctx.game.trash_len(opp);
    let own_sukamon = ctx
        .game
        .trash(ctx.controller)
        .iter()
        .filter(|c| {
            ctx.registry
                .get(c)
                .is_some_and(|d| query::PRINTED_1.matches(&d))
        })
        .count();
    opp_trash >= 16 || own_sukamon >= 3
}

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    if !condition_met(ctx) {
        return Ok(Outcome::Nothing);
    }
    // "change 1 of your opponent's Digimon …" — mandatory when a target exists (no "may").
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &OVERRIDE_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::OverrideCardInfo {
        targets: vec![target],
        name: Some(crate::rename::BT11_043.name()),
        colors: vec![Color::White],
        base_dp: Some(3000),
        duration: Duration::UntilEndOfOpponentsNextTurn,
    }]))
}

/// Count of OTHER field Digimon (both players) with [Sukamon] in their name — the ＜Security Attack＞
/// scaling for `[When Attacking]`.
fn other_sukamon_count(ctx: &Ctx, me: Iid) -> i32 {
    let mut n = 0;
    for __seat in 0..2usize {
        for inst in ctx.game.battle(__seat) {
            if inst.iid() == me {
                continue; // "other"
            }
            // Field-Digimon TYPE off the printed top (M1 never overrides card_type), but the NAME
            // through the instance-aware single source so a Digimon CHANGED into [Sukamon] by M1
            // (Q2080) counts here (and is a valid sacrifice cost — Q2078).
            let is_sukamon = top_card_def(ctx.game, ctx.registry, inst.iid())
                .is_some_and(|d| d.is_digimon())
                && ctx.matches_name(&inst.iid(), &query::PRINTED_1);
            if is_sukamon {
                n += 1;
            }
        }
    }
    n
}

fn when_attacking(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let n = other_sukamon_count(ctx, me.clone());
    if n == 0 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![me],
        keyword: Kw::SecurityAttack(n),
        duration: Duration::ThisTurn,
    }]))
}

/// Both players' field Digimon with [Sukamon] in their name, EXCLUDING `me` (the carrier). Q2078: the
/// cost may delete an OPPONENT's [Sukamon], so scan both sides.
fn other_sukamon_targets(ctx: &Ctx, me: Iid) -> Vec<Iid> {
    let mut out = Vec::new();
    for __seat in 0..2usize {
        for inst in ctx.game.battle(__seat) {
            if inst.iid() == me {
                continue;
            }
            // Field-Digimon TYPE off the printed top (M1 never overrides card_type), but the NAME
            // through the instance-aware single source so a Digimon CHANGED into [Sukamon] by M1
            // (Q2080) counts here (and is a valid sacrifice cost — Q2078).
            let is_sukamon = top_card_def(ctx.game, ctx.registry, inst.iid())
                .is_some_and(|d| d.is_digimon())
                && ctx.matches_name(&inst.iid(), &query::PRINTED_1);
            if is_sukamon {
                out.push(inst.iid());
            }
        }
    }
    out
}

static INHERITED_WOULD_BE_DELETED_PREVENT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldBeDeleted { iid, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(host) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != host {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::DeleteField {
            may_decline: false,
            candidates: |ctx| {
                let Some(host) = ctx.self_iid.clone() else {
                    return vec![];
                };
                other_sukamon_targets(ctx, host)
            },
            read: None,
            prompt: &DELETE_COST_PICK,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT11-043",
    name: "スカモン大王",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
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
        // [Special Digivolution Condition] [Digivolve] 3 from Lv.4 w/[Sukamon] in name.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            name: Some("スカモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MUTANT],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] If your opponent has 16 or more cards in their trash, or you have 3 or more cards with [Sukamon] in their names in your trash, change 1 of your opponent's Digimon into a white Digimon with 3000 DP and an original name of [Sukamon] until the end of your opponent's turn.",
                "【登場時】【進化時】相手のトラッシュが16枚以上あるか、自分のトラッシュに名称に「スカモン」を含むカードが3枚以上あるとき、次の相手のターン終了まで、相手のデジモン1体を元々の名称「スカモン」・白・DP3000に変更する。",
                "【登場時】【進化時】對方廢卡區有16張卡片以上，或在我方廢卡區中名稱包含「大便獸」的卡片有3張以上時，在下一個對方回合結束前，將對方1隻數碼寶貝變成原始名稱「大便獸」・白・DP3000。",
                "【登场时】【进化时】当对方的废弃区中有16张或更多卡牌时，或当我方的废弃区中有3张或更多名称中包含“大便兽”的卡牌时，直到下个对方的回合结束为止，将对方1只数码宝贝变更为原本的名称为“大便兽”·白色·DP3000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] For each other Digimon with [Sukamon] in its name in play, this Digimon gains ＜Security Attack +1＞ for the turn.",
                "【アタック時】このターンの間、名称に「スカモン」を含む他のデジモン1体ごとに、このデジモンは≪セキュリティアタック+1≫を得る。",
                "【攻擊時】此回合內，每有1隻其他名稱包含「大便獸」的數碼寶貝，此數碼寶貝獲得《安全區攻擊+1》。",
                "【攻击时】本回合中，场上每存在1只名称中包含“大便兽”的其它数码宝贝，此数码宝贝获得《安防攻击+1》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would be deleted, by deleting 1 other Digimon with [Sukamon] in its name, prevent that deletion.",
                "【お互いのターン】このデジモンが消滅するとき、名称に「スカモン」を含む他のデジモン1体を消滅させることで、消滅しない。",
                "【雙方回合】此數碼寶貝將消滅時，消滅1隻其他名稱包含「大便獸」的數碼寶貝，即不會消滅。",
                "【双方的回合】当此数码宝贝将要被消灭时，可消灭另1只名称中包含“大便兽”的数码宝贝，并使此数码宝贝不会被消灭。",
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
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking(ctx),
            },
        ),
        Effect::staged(
            When::WouldBeDeleted,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                stages: &INHERITED_WOULD_BE_DELETED_PREVENT_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "スカモン", // a Lv.4 [Sukamon]-name source (the special digivolve line)
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "BlueGuy",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static SUKA: CardDef = CardDef {
        number: "T-SUKA",
        name: "スカモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A weak security Digimon (DP 1000) — KingSukamon (6000) wins each security battle and SURVIVES,
    // so the `[When Attacking]` ＜Security Attack＞ grant is still readable on it afterwards. (T-FOE is
    // 8000 and would delete the 6000 attacker in the first security battle.)
    static WEAKSEC: CardDef = CardDef {
        number: "T-WSEC",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // A Lv.6 that only a Lv.5 may digivolve into.
    static LV6_FROM_5: CardDef = CardDef {
        number: "T-L6",
        name: "Sixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 1,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    // The file said Lv.3 while the card prints Lv.5 — beside a Form line printing Ultimate, which
    // no Lv.3 can be. Every "level N or lower / higher" reading of this Digimon answered wrong.
    // Set `level` back to `Some(3)` to fail.
    #[test]
    fn kingsukamon_is_a_level_5_source() {
        let reg = Registry::new(vec![&CARD, &LV6_FROM_5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT11-043"]));
        g.players[0].hand = vec!["T-L6".into()];
        g.players[0].deck = vec!["T-L6".into()]; // §8-1-3 bonus draw source
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                }),
            "a from-Lv.5 requirement accepts KingSukamon"
        );
    }

    // [When Digivolving] with the condition met (opponent has 16+ trash): the foe becomes a white
    // [Sukamon] with 3000 DP — its effective name/colour/DP change (M1).
    #[test]
    fn override_changes_foe_to_white_sukamon_3000() {
        let reg = Registry::new(vec![&CARD, &SRC, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 40;
        // KingSukamon digivolves onto a Lv.4 [Sukamon] source (the special line, cost 3).
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT11-043".into()];
        g.players[0].deck = vec!["T-SRC".into(); 3]; // §8-1-3 draw fodder
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        g.players[1].trash = vec!["T-FOE".into(); 16]; // condition: opponent ≥16 trash
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Number(0)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::name_matches_is(c, &reg, 10, "スカモン"),
            "foe renamed to [Sukamon]"
        );
        assert_eq!(
            crate::effective_colors(c, &reg, 10),
            vec![Color::White],
            "foe recoloured white"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            3000,
            "foe base DP overridden to 3000"
        );
    }

    // Condition NOT met (low trash, < 3 own [Sukamon]) → no override.
    #[test]
    fn no_override_when_condition_unmet() {
        let reg = Registry::new(vec![&CARD, &SRC, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT11-043".into()];
        g.players[0].deck = vec!["T-SRC".into(); 3];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        // opponent has only 2 trash cards; controller has 0 [Sukamon] in trash.
        g.players[1].trash = vec!["T-FOE".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Number(0));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !crate::name_matches_is(c, &reg, 10, "スカモン"),
            "no override: foe keeps its name"
        );
        assert_eq!(crate::effective_dp(c, &reg, 10), 8000, "foe DP unchanged");
    }

    // [When Attacking]: with 2 other [Sukamon] in play, KingSukamon gains ＜Security Attack +2＞.
    #[test]
    fn when_attacking_scales_security_attack() {
        let reg = Registry::new(vec![&CARD, &SUKA, &FOE, &WEAKSEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT11-043"]));
        g.players[0].battle.push(inst(2, &["T-SUKA"])); // other [Sukamon] #1
        g.players[1].battle.push(inst(3, &["T-SUKA"])); // other [Sukamon] #2 (opponent's also counts)
        // Weak security (DP 1000) so the 6000 attacker survives every security battle and keeps the grant.
        g.players[1].security = vec!["T-WSEC".into(), "T-WSEC".into(), "T-WSEC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::SecurityAttack(2)),
            "＜Security Attack +2＞ from 2 other [Sukamon] in play"
        );
    }

    // effects[0] [On Play] (a direct hand play, not a digivolution): with the condition met, the foe
    // becomes a white [Sukamon] with 3000 DP — exercises effects[0] specifically (existing tests only
    // drove the shared body via [When Digivolving]).
    #[test]
    fn on_play_from_hand_overrides_foe_to_white_sukamon() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 7;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT11-043".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        g.players[1].trash = vec!["T-FOE".into(); 16]; // condition: opponent >=16 trash
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Number(0)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            3000,
            "foe base DP overridden to 3000 via the direct-play [On Play] box"
        );
    }

    static DEL43: CardDef = CardDef {
        number: "T-DEL43",
        name: "Deletermon43",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // effects[3] inherited `[All Turns]` `When::WouldBeDeleted`: KingSukamon buried under a host —
    // deleting the host offers preventing it by deleting another [Sukamon].
    #[test]
    fn inherited_prevent_by_deleting_other_sukamon() {
        static HOST43: CardDef = CardDef {
            number: "T-HOST43",
            name: "Hostmon43",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST43, &SUKA, &DEL43]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT11-043", "T-HOST43"]));
        g.players[0].battle.push(inst(2, &["T-SUKA"])); // other [Sukamon] — the prevent cost target
        g.players[0].battle.push(inst(3, &["T-DEL43"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_gate = true;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "prevent gate offered");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the host (and buried KingSukamon) survived"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the other [Sukamon] was deleted as the cost"
        );
    }

    // M1 cross-interaction (Q2080): an opponent Digimon CHANGED into an original name of [Sukamon] by
    // an override buff counts as "[Sukamon] in name" for `[When Attacking]` — the count reads the
    // instance-aware effective name (`ctx.name_contains`), not the printed name. Revert the fix to the
    // printed `name_contains(d, ...)` and this FAILS: "BlueGuy" (the printed name) never counts.
    #[test]
    fn when_attacking_counts_m1_overridden_sukamon() {
        let reg = Registry::new(vec![&CARD, &FOE, &WEAKSEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT11-043"]));
        // An opponent "BlueGuy" with an M1 override renaming it to [Sukamon] — must count.
        let mut foe = inst(3, &["T-FOE"]);
        foe.buffs_mut().push(crate::Buff::rule(
            crate::BuffKind::OverrideCardInfo {
                name: Some("スカモン".to_string()),
                colors: Vec::new(),
                base_dp: None,
            },
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(foe);
        g.players[1].security = vec!["T-WSEC".into(), "T-WSEC".into(), "T-WSEC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "the M1-overridden [Sukamon] opponent counts → ＜Security Attack +1＞"
        );
    }

    // A Lv.3 under-card named [Agumon] — the BT17-102 `gains_low_level_stack_names` fodder.
    static UNDER3: CardDef = CardDef {
        number: "T-U3",
        name: "アグモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    // (Q2082/Q2903): the target is a REAL BT17-102 Greymon (`[All Turns] gains all the
    // names of level 3 or lower cards in its digivolution cards`) with a Lv.3 [Agumon] under it —
    // an EFFECT-granted name layer, not a (Rule). M1's override renames it to [Sukamon] (Q2080),
    // which must REPLACE the printed "Greymon" but leave the gained "Agumon" name live (Q2082's
    // general rule, applied to the specific case Q2903 confirms is an effect grant).
    //
    #[test]
    fn override_keeps_targets_gained_stack_name_q2082() {
        let greymon = crate::cards::card("BT17-102").expect("BT17-102 is a registered card");
        let reg = Registry::new(vec![&CARD, &SRC, greymon, &UNDER3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT11-043".into()];
        g.players[0].deck = vec!["T-SRC".into(); 3];
        // BT17-102 Greymon on top of a Lv.3 [Agumon] under-card — the gained-name fodder.
        g.players[1].battle.push(inst(10, &["T-U3", "BT17-102"]));
        g.players[1].trash = vec!["T-FOE".into(); 16]; // condition: opponent ≥16 trash
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Number(0)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::name_matches_is(c, &reg, 10, "スカモン"),
            "the override name [Sukamon] matches"
        );
        assert!(
            crate::name_matches_is(c, &reg, 10, "アグモン"),
            "the [All Turns]-GAINED stack name [Agumon] survives the override"
        );
        assert!(
            !crate::name_matches_is(c, &reg, 10, "グレイモン"),
            "the printed top name [Greymon] was REPLACED, not unioned (Q2080)"
        );
    }

    // Review triage (item 1): the CONTAINS mirror of
    // `override_keeps_targets_gained_stack_name_q2082`, driven through the SAME real
    // `Action::Digivolve` → `Op::OverrideCardInfo` path (not a hand-built board). The `_is` test
    // above already exercises `name_matches_is_at`'s fix end to end; `name_matches_contains_at`
    // only had a pure-function unit test (`state.rs::override_contains_unions_with_gained_stack_name`),
    // which hand-builds the board and calls the function directly — it cannot catch a bug in the
    // `Op`'s own execution path (duration resolution, buff push order, or anything else the real
    // engine does between `Action::Digivolve` and the committed board this test reads).
    //
    #[test]
    fn override_keeps_targets_gained_stack_name_contains_q2082() {
        let greymon = crate::cards::card("BT17-102").expect("BT17-102 is a registered card");
        let reg = Registry::new(vec![&CARD, &SRC, greymon, &UNDER3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT11-043".into()];
        g.players[0].deck = vec!["T-SRC".into(); 3];
        // BT17-102 Greymon on top of a Lv.3 [Agumon] under-card — the gained-name fodder.
        g.players[1].battle.push(inst(10, &["T-U3", "BT17-102"]));
        g.players[1].trash = vec!["T-FOE".into(); 16]; // condition: opponent ≥16 trash
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Number(0)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::name_matches_contains(c, &reg, 10, "スカ"),
            "the override name [Sukamon] contains-matches \"Suka\""
        );
        assert!(
            crate::name_matches_contains(c, &reg, 10, "アグ"),
            "the [All Turns]-GAINED stack name [Agumon] still contains-matches \"Agu\" \
             after the override — the contains-mirror of the _is test above"
        );
        assert!(
            !crate::name_matches_contains(c, &reg, 10, "Grey"),
            "the printed top name [Greymon] was REPLACED, not unioned (Q2080)"
        );
    }

    // Q2081 (this card's own official Q&A, verbatim example — BT15-035 Geremon): the (Rule) name
    // alias ("Also treated as [Numemon]") is DIFFERENT from an effect grant — M1's override sweeps
    // it away along with the printed name. Proves the fix (which lets an EFFECT-granted
    // name survive) did NOT over-correct into also keeping (Rule)-granted names.
    #[test]
    fn override_drops_targets_rule_granted_alias_q2081() {
        let geremon = crate::cards::card("BT15-035").expect("BT15-035 is a registered card");
        let reg = Registry::new(vec![&CARD, &SRC, geremon]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT11-043".into()];
        g.players[0].deck = vec!["T-SRC".into(); 3];
        g.players[1].battle.push(inst(10, &["BT15-035"]));
        g.players[1].trash = vec!["T-FOE".into(); 16]; // condition: opponent ≥16 trash
        // Sanity (Q2516/Q2517): before the override, Geremon's (Rule) makes it answer to [Numemon].
        let pre = g.clone();
        assert!(
            crate::name_matches_is(&pre, &reg, 10, "ヌメモン"),
            "sanity: the (Rule) alias is live before any override"
        );
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Number(0)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::name_matches_is(c, &reg, 10, "スカモン"),
            "the override name [Sukamon] matches"
        );
        assert!(
            !crate::name_matches_is(c, &reg, 10, "ヌメモン"),
            "Q2081: the (Rule)-granted alias [Numemon] is GONE once the override is live"
        );
    }

    // §15-7-2 (Q5599): the other [Sukamon] can't be deleted by effects, so the prevention's
    // cost goes unpaid and the host (with KingSukamon buried under it) leaves anyway.
    #[test]
    fn an_undeletable_sukamon_lets_the_host_be_deleted() {
        static HOST43B: CardDef = CardDef {
            number: "T-HOST43",
            name: "Hostmon43",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST43B, &SUKA, &DEL43]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT11-043", "T-HOST43"]));
        let mut sac = inst(2, &["T-SUKA"]);
        sac.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(sac);
        g.players[0].battle.push(inst(3, &["T-DEL43"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(guard < 20, "the decision loop terminated");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the immune [Sukamon] survived — the cost went unpaid"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "§15-7-2: an unpaid cost buys no prevention — the host was deleted"
        );
    }
}
