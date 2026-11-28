//! BT14-023 Ikkakumon（イッカクモン） — Digimon / Blue / Lv.4 / DP 5000 / play 5 / digivolve Blue 2 from Lv.3
//! Traits: Sea Beast · Form Champion · Attribute Vaccine
//! [Effect]
//!   [When Digivolving] Trash any 2 digivolution cards from your opponent's Digimon.
//!   [When Attacking][Once Per Turn] Until the end of your opponent's turn, 1 of your opponent's
//!     Digimon with as many or fewer digivolution cards as this Digimon can't attack.
//! [Inherited] [When Attacking][Once Per Turn] Until the end of your opponent's turn, 1 of your
//!   opponent's Digimon with as many or fewer digivolution cards as this Digimon can't attack.
//! [Security] (none)
//! Q&A: Q2392 — the "can't attack" target is locked in at the timing the effect activates (snapshot
//!   of digivolution-card counts); a later increase doesn't free it. Q2393 — the [When Digivolving]
//!   trash may take 1 card each from 2 different opponent Digimon (the 2 trashes can split).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_023::CANT_ATTACK_PICK;
use crate::decision::prompt::catalog::bt14_023::TRASH_PICK;

/// `iid`'s digivolution-card count (cards under the top). 0 for an unknown iid.
fn dv_count(game: Board<'_>, iid: Iid) -> usize {
    game.instance(&iid)
        .map(|i| i.digivolution_len())
        .unwrap_or(0)
}

/// [When Digivolving]: trash any 2 digivolution cards from the opponent's Digimon (split allowed).
fn when_digivolving_trash2(ctx: &Ctx) -> RunResult {
    // Build the combined pool of opponent under-cards: (iid, stack_index, card).
    let mut pool: Vec<(Iid, usize, CardId)> = Vec::new();
    for iid in ctx.all_digimons(Filter::opponent_digimon()) {
        if let Some(inst) = ctx.game.instance(&iid) {
            for (pos, source_id, _d) in inst.under_cards_with_ids(ctx.registry) {
                pool.push((iid.clone(), pos, source_id.to_string()));
            }
        }
    }
    if pool.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let want = u8::try_from(pool.len().min(2)).unwrap_or(2);
    let picks = ctx.choose_under_locations_prompt(
        &pool
            .iter()
            .map(|&(ref host, position, _)| (host.clone(), position))
            .collect::<Vec<_>>(),
        (want, want),
        &TRASH_PICK,
    )?;
    // Group the picked positions by Digimon into one TrashDigivolutionAt per iid.

    let ops: Vec<Op> = Simultaneous::TrashDigivolution(DigivolutionTrash::Chosen {
        cards: picks,
        count: None,
    })
    .into_ops();
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// [When Attacking] (top + inherited): 1 opponent Digimon with ≤ this Digimon's dv-count can't
/// attack until the end of the opponent's turn (Q2392 snapshot at activation).
fn when_attacking_lock(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let my_count = dv_count(ctx.game, me);
    // Snapshot: opponent Digimon whose digivolution-card count ≤ mine (Q2392 — the candidate set is
    // fixed here; the restriction is applied as a static buff that survives later count changes).
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .filter(|iid| dv_count(ctx.game, iid.clone()) <= my_count)
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &CANT_ATTACK_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Restrict {
        iid: target,
        restriction: Restriction::Attack,
        duration: until_their_turn_end(ctx),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-023",
    name: "イッカクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::SEA_BEAST],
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
                "[When Digivolving] Trash any 2 digivolution cards from your opponent's Digimon.",
                "【進化時】相手のデジモンの進化元を選んで2枚破棄する。",
                "【進化時】選擇並廢除2張對方數碼寶貝的進化元卡。",
                "【进化时】选择并丢弃对方数码宝贝的2张进化源。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】［ターンに1回］",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] Until the end of your opponent's turn, 1 of your opponent's Digimon with as many or fewer digivolution cards as this Digimon can't attack.",
                "【アタック時】［ターンに1回］相手のターン終了まで、進化元の枚数がこのデジモン以下の相手のデジモン1体はアタックできない。",
                "【攻擊時】［每回合1次］在對方回合結束前，對方1隻進化元卡張數少於等於此數碼寶貝的數碼寶貝無法攻擊。",
                "【攻击时】[每回合1次]直到对方的回合结束为止，对方1只进化源张数不多于此数码宝贝进化源张数的数码宝贝无法进行攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】［ターンに1回］",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] Until the end of your opponent's turn, 1 of your opponent's Digimon with as many or fewer digivolution cards as this Digimon can't attack.",
                "【アタック時】［ターンに1回］相手のターン終了まで、進化元の枚数がこのデジモン以下の相手のデジモン1体はアタックできない。",
                "【攻擊時】［每回合1次］在對方回合結束前，對方1隻進化元卡張數少於等於此數碼寶貝的數碼寶貝無法攻擊。",
                "【攻击时】[每回合1次]直到对方的回合结束为止，对方1只进化源张数不多于此数码宝贝进化源张数的数码宝贝无法进行攻击。",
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
                run: |ctx| when_digivolving_trash2(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_attacking_lock(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_attacking_lock(ctx),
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
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static OPP_TOP: CardDef = CardDef {
        number: "T-OTOP",
        name: "OppTop",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static UA: CardDef = CardDef {
        number: "T-UA",
        name: "Undermon A",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static UB: CardDef = CardDef {
        number: "T-UB",
        name: "Undermon B",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: trash 2 digivolution cards split across two opponent Digimon (Q2393).
    #[test]
    fn when_digivolving_trashes_2_across_digimon() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP_TOP, &UA, &UB]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SRC"])); // digivolve source
        g.players[0].hand = vec!["BT14-023".into()];
        g.players[0].deck = vec!["T-OTOP".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(20, &["T-UA", "T-OTOP"])); // 1 dv-card
        g.players[1].battle.push(inst(21, &["T-UB", "T-OTOP"])); // 1 dv-card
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
                // Two candidates in the combined pool → pick both (split across the two Digimon).
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 20)
                .unwrap()
                .stack(),
            vec!["T-OTOP".to_string()],
            "iid 20 lost its dv-card"
        );
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 21)
                .unwrap()
                .stack(),
            vec!["T-OTOP".to_string()],
            "iid 21 lost its dv-card (split trash)"
        );
    }

    // [When Attacking]: a ≤-dv-count opponent Digimon is restricted from attacking.
    #[test]
    fn when_attacking_locks_le_dvcount_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP_TOP, &UA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        // Ikkakumon attacker with 1 dv-card (count 1).
        g.players[0].battle.push(inst(1, &["T-UA", "BT14-023"]));
        g.players[1].battle.push(inst(20, &["T-OTOP"])); // 0 dv-cards ≤ 1 → eligible
        g.players[1].security = vec![SecCard::down("T-UA".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            crate::collect_modifiers(e.committed(), &reg, 20)
                .contains(&Modifier::Restrict(Restriction::Attack)),
            "the ≤-dv-count opponent can't attack"
        );
    }

    static HOST23: CardDef = CardDef {
        number: "T-HOST23",
        name: "Hostmon23",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    // inherited [When Attacking][OPT]: Ikkakumon must be BURIED for ActiveAt::Inherited to be live.
    #[test]
    fn inherited_when_attacking_locks_le_dvcount_opponent() {
        let reg = Registry::new(vec![&CARD, &HOST23, &OPP_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        // Ikkakumon buried under a host — the carrier instance's dv-count is 1 (Ikkakumon itself).
        g.players[0].battle.push(inst(1, &["BT14-023", "T-HOST23"]));
        g.players[1].battle.push(inst(20, &["T-OTOP"])); // 0 dv-cards <= 1 -> eligible
        g.players[1].security = vec![SecCard::down("T-UA".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            crate::collect_modifiers(e.committed(), &reg, 20)
                .contains(&Modifier::Restrict(Restriction::Attack)),
            "the inherited box also restricts the eligible opponent"
        );
    }
}
