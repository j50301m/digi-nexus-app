//! BT15-032 Plesiomon (X Antibody)（プレシオモンX抗体） — Digimon / Blue / Lv.6 / DP 13000 / play 13 / digivolve Blue 5
//!   from Lv.5
//! Traits: Plesiosaur · X-Antibody · Form Mega · Attribute Data
//! [Special Digivolution Condition] [Digivolve] [Plesiomon]: Cost 2
//! [Effect]
//!   [When Digivolving] [When Attacking] [Once Per Turn] Return 1 of your opponent's Digimon with as
//!     many or fewer digivolution cards as this Digimon to the hand.
//!   [Opponent's Turn] When an opponent's Digimon with as many or fewer digivolution cards as this
//!     Digimon attacks, if [Plesiomon] or [X Antibody] is in this Digimon's digivolution cards, gain 2
//!     memory.
//! [Inherited] (none)
//! [Security] (none)
//!
//! - `[When Digivolving]`+`[When Attacking][OPT]` (one body, ONE shared `[Once Per Turn]` key would
//!   require the dual-event When; the printed boxes are two `[OPT]` self-triggers — each its own §15-14
//!   key, faithful to "[When Digivolving][When Attacking][Once Per Turn]" = once per timing): return 1
//!   opp Digimon whose dv-count ≤ this Digimon's to the hand.
//!
//! References: Q1827, Q1834, §2-3-1-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_032::RETURN_PICK;

/// `iid`'s digivolution-card count (cards under the top). 0 for an unknown iid.
fn dv_count(game: Board<'_>, iid: Iid) -> usize {
    game.instance(&iid)
        .map(|i| i.digivolution_len())
        .unwrap_or(0)
}

/// "[Plesiomon] or [X Antibody] is in this Digimon's digivolution cards" — scan the cards UNDER the
/// top. "[X Antibody]" is a §2-3-1-2 exact NAME reference: Q1827/Q1834 answer this exact idiom with
/// "having a card with [X Antibody] in its traits doesn't count", so only a card actually named
/// [X Antibody] (BT9-109, which carries no such trait) matches — never an X-Antibody-TRAIT Digimon.
/// BOTH brackets are bare, so BOTH are §2-3-1-2 exact names — Q1827 answers this
/// idiom as "a card whose name IS EITHER [Plesiomon] OR [X Antibody]", one ruling covering the
/// pair. This card itself ("Plesiomon (X Antibody)") is therefore not a match when buried.
fn plesiomon_or_x_under(ctx: &Ctx, me: Iid) -> bool {
    name_in_under_cards(
        ctx,
        me.clone(),
        &crate::card_query::catalog::bt15_032::NAME_EXACT_1,
    ) || name_in_under_cards(ctx, me, &crate::card_query::catalog::bt15_032::NAME_EXACT_2)
}

fn return_le_dv_opponent(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // For [When Attacking], scope to the carrier's own self-trigger.
    if let Event::Attacking { iid, .. } = &ctx.event
        && *iid != me
    {
        return Ok(Outcome::Nothing);
    }
    let cap = dv_count(ctx.game, me);
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .filter(|iid| dv_count(ctx.game, iid.clone()) <= cap)
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx
            .pick_from_iids_prompt(cands, 1, 1, &RETURN_PICK)?
            .first()
        {
            Some(victim) => Outcome::Sequence(vec![Op::ReturnToHand {
                iid: victim.clone(),
            }]),
            None => Outcome::Nothing,
        },
    )
}

fn attack_trigger(ctx: &Ctx) -> bool {
    if ctx.game.turn() == ctx.controller {
        return false;
    }
    let Some(me) = ctx.self_iid.clone() else {
        return false;
    };
    let Event::Attacking { iid: attacker, .. } = &ctx.event else {
        return false;
    };
    dv_count(ctx.game, attacker.clone()) <= dv_count(ctx.game, me)
}

fn opponent_attack_gain(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "if [Plesiomon] or [X Antibody] is in this Digimon's digivolution cards".
    if !plesiomon_or_x_under(ctx, me) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 2,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-032",
    name: "プレシオモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Plesiomon]: Cost 2
        DigivolveReq {
            cost: 2,
            name_exact: Some("プレシオモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::PLESIOSAUR, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】［ターンに1回］",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] Return 1 of your opponent's Digimon with as many or fewer digivolution cards as this Digimon to the hand.",
                "【進化時】【アタック時】［ターンに1回］進化元の枚数がこのデジモン以下の相手のデジモン1体を手札に戻す。",
                "【進化時】【攻擊時】［每回合1次］將對方1隻進化元卡張數少於等於此數碼寶貝的數碼寶貝放回手牌。",
                "【进化时】【攻击时】[每回合1次]将对方1只进化源张数不多于此数码宝贝进化源张数的数码宝贝放回到其手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn]",
                "【相手のターン】",
                "【對方回合】",
                "【对方的回合】",
            )),
            text: PromptText::new(
                "[Opponent's Turn] When an opponent's Digimon with as many or fewer digivolution cards as this Digimon attacks, if [Plesiomon] or [X Antibody] is in this Digimon's digivolution cards, gain 2 memory.",
                "【相手のターン】進化元の枚数がこのデジモン以下の相手のデジモンがアタックしたとき、このデジモンの進化元に「プレシオモン」/「X抗体」があるなら、メモリー+2。",
                "【對方回合】對方進化元卡張數少於等於此數碼寶貝的數碼寶貝攻擊時，若此數碼寶貝的進化元中有「蛇頸龍獸」/「X抗體」，記憶體+2。",
                "【对方的回合】当对方进化源张数不多于此数码宝贝进化源张数的数码宝贝进行攻击时，若此数码宝贝的进化源中存在“蛇颈龙兽”/“X抗体”，则内存值+2。",
            ),
        },
    ],
    effects: {
        static BOX_0: EffectBox = EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| return_le_dv_opponent(ctx),
        };
        &[
            BOX_0.at(When::WhenDigivolving),
            BOX_0.at(When::WhenAttacking),
            Effect::new(
                When::WhenOpponentAttacks,
                EffectBox {
                    turn: TurnScope::OpponentTurn,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: Some(EffectCondition::AtTrigger(attack_trigger)),
                    run: |ctx| opponent_attack_gain(ctx),
                },
            ),
        ]
    },
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PLESIOMON: CardDef = CardDef {
        number: "T-PLES",
        name: "プレシオモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_LOW: CardDef = CardDef {
        number: "T-OL",
        name: "OppLow",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_HI: CardDef = CardDef {
        number: "T-OH",
        name: "OppHi",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // BT9-109's shape: an Option NAMED [X Antibody] with no [X-Antibody] trait (Q1827).
    static XAB_OPTION: CardDef = CardDef {
        number: "T-XAB",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    // The inverse fixture: the [X-Antibody] TRAIT under a name matching NEITHER bracket.
    static XTRAIT5: CardDef = CardDef {
        number: "T-XT5",
        name: "Traitmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn special_digivolve_and_traits() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("プレシオモン") && r.cost == 2)
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体")
        );
    }

    // [When Attacking]: return 1 opp Digimon with dv-count ≤ this Digimon's.
    #[test]
    fn when_attacking_returns_le_dv_opponent() {
        let reg = Registry::new(vec![&CARD, &UNDER, &PLESIOMON, &OPP_LOW, &OPP_HI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 50;
        // Plesiomon(X) with 2 dv cards (Plesiomon + Under) → dv-count 2.
        g.players[0]
            .battle
            .push(inst(1, &["T-PLES", "T-UND", "BT15-032"]));
        g.players[1].battle.push(inst(20, &["T-UND", "T-OL"])); // 1 dv card ≤ 2
        g.players[1]
            .battle
            .push(inst(21, &["T-UND", "T-UND", "T-UND", "T-OH"])); // 3 dv > 2
        g.players[1].security = vec![SecCard::down("T-OL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut ret_opts: Option<Vec<crate::Iid>> = None;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    ret_opts = Some(options.clone());
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            ret_opts
                .as_ref()
                .is_some_and(|o| o.contains(&20) && !o.contains(&21)),
            "only the ≤-dv opponent is offered"
        );
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 20),
            "the ≤-dv opp was returned"
        );
    }

    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    // [When Digivolving]: same return-le-dv-opponent effect, fired by digivolving into Plesiomon(X).
    #[test]
    fn when_digivolving_returns_le_dv_opponent() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP_LOW, &OPP_HI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 15;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S5"]));
        g.players[0].hand = vec!["BT15-032".into()];
        g.players[0].deck = vec!["T-S5".into(); 2]; // §8-1-3 draw
        g.players[1].battle.push(inst(20, &["T-OL"])); // 0 dv ≤ 0 (carrier's dv-count after digivolve = 1)
        g.players[1]
            .battle
            .push(inst(21, &["T-OL", "T-OL", "T-OH"])); // 2 dv > carrier's
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut ret_opts: Option<Vec<crate::Iid>> = None;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    ret_opts = Some(options.clone());
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            ret_opts.as_ref().is_some_and(|o| o.contains(&20)),
            "the ≤-dv opponent is offered"
        );
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 20),
            "the ≤-dv opp was returned"
        );
    }

    // [Opponent's Turn]: a ≤-dv opponent attacks, with a [Plesiomon]-named card under → gain 2.
    // Discriminator for the OWN-NAME half: "[Plesiomon]" is bare, so it is a §2-3-1-2
    // EXACT name. A buried copy of THIS card is printed "Plesiomon (X Antibody)" — it CONTAINS
    // [Plesiomon] but is not named it, and its [X-Antibody] trait is not the name [X Antibody]
    // either (Q1827), so it satisfies neither bracket. The old `name_contains` read accepted it.
    #[test]
    fn buried_self_no_longer_satisfies_the_plesiomon_half() {
        let reg = Registry::new(vec![&CARD, &OPP_LOW]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 0;
        g.next_iid = 50;
        // Both cards are BT15-032: the buried one is "Plesiomon (X Antibody)" — neither an exact
        // [Plesiomon] nor an [X Antibody] by name.
        g.players[0].battle.push(inst(1, &["BT15-032", "BT15-032"]));
        g.players[1].battle.push(inst(20, &["T-OL"]));
        let before_mem = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.first().copied().into_iter().collect()))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle, "the run drained");
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            before_mem,
            "a buried \"Plesiomon (X Antibody)\" matches neither bracket — no memory gain"
        );
    }

    #[test]
    fn opponent_attack_gains_two_with_plesiomon_under() {
        let reg = Registry::new(vec![&CARD, &UNDER, &PLESIOMON, &OPP_LOW]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (p1 attacks); Plesiomon's controller is p0
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 0;
        g.next_iid = 50;
        // The [Opponent's Turn] box is only live on the TOP card, so Plesiomon(X) is the top. The
        // buried card is the one NAMED exactly [Plesiomon]: made this bracket a §2-3-1-2
        // exact name, so a buried second copy of THIS card ("Plesiomon (X Antibody)") no longer
        // satisfies it — see `buried_self_no_longer_satisfies_the_plesiomon_half`.
        g.players[0].battle.push(inst(1, &["T-PLES", "BT15-032"]));
        // Opponent attacker with 0 dv cards (≤ 1) attacking the player.
        g.players[1].battle.push(inst(20, &["T-OL"]));
        let before_mem = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            before_mem + 2,
            "gained 2 memory ([Plesiomon]-named under + ≤-dv attacker)"
        );
    }

    // §2-3-1-2 / Q1827: a card NAMED [X Antibody] under the top satisfies the bracket.
    #[test]
    fn opponent_attack_gains_two_with_named_x_antibody_under() {
        let reg = Registry::new(vec![&CARD, &XAB_OPTION, &OPP_LOW]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 0;
        g.next_iid = 50;
        // top BT15-032; under = the [X Antibody] Option (a NAME match, no [X-Antibody] trait).
        g.players[0].battle.push(inst(1, &["T-XAB", "BT15-032"]));
        g.players[1].battle.push(inst(20, &["T-OL"]));
        let before_mem = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            before_mem + 2,
            "a card NAMED [X Antibody] under the top → gain 2"
        );
    }

    // Q1827/Q1834: an under-card carrying only the [X-Antibody] TRAIT does NOT satisfy the bracket.
    #[test]
    fn opponent_attack_no_gain_with_x_antibody_trait_only_under() {
        let reg = Registry::new(vec![&CARD, &XTRAIT5, &OPP_LOW]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 0;
        g.next_iid = 50;
        // top BT15-032; under = a Lv.5 whose only claim is the [X-Antibody] TRAIT (name "Traitmon").
        g.players[0].battle.push(inst(1, &["T-XT5", "BT15-032"]));
        g.players[1].battle.push(inst(20, &["T-OL"]));
        let before_mem = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        // The attack itself resolved (security check ran) — only the gated memory gain is missing.
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            before_mem,
            "the [X-Antibody] TRAIT is not the NAME [X Antibody] → no memory gain"
        );
    }

    // [Opponent's Turn]: without [Plesiomon]/[X-Antibody] under → no memory gain.
    #[test]
    fn opponent_attack_no_gain_without_x_under() {
        let reg = Registry::new(vec![&CARD, &UNDER, &OPP_LOW]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 0;
        g.next_iid = 50;
        // Plesiomon(X) on top with a plain under-card (no Plesiomon/X-Antibody trait).
        g.players[0].battle.push(inst(1, &["T-UND", "BT15-032"])); // top BT15-032, under T-UND (plain)
        g.players[1].battle.push(inst(20, &["T-OL"]));
        let before_mem = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            before_mem,
            "no gain without [Plesiomon]/[X-Antibody] under"
        );
    }
}
