//! BT14-029 Plesiomon（プレシオモン） — Digimon / Blue / Lv.6 / DP 11000 / play 11 / digivolve Blue 3 from Lv.5
//! Traits: Plesiosaur · Form Mega · Attribute Data
//! [Effect]
//!   [When Digivolving] Trash any 3 digivolution cards from your opponent's Digimon.
//!   [When Attacking][Once Per Turn] If your opponent has no Digimon with as many or more
//!     digivolution cards as this Digimon, unsuspend this Digimon.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2398 — the 3 trashes may split across the opponent's Digimon (e.g. 1 each from 3, or 2+1).
//!   Q2399 — "no Digimon with as many or more digivolution cards" is satisfied when the opponent has
//!   NO Digimon at all, so the unsuspend works on an empty opponent board.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_029::TRASH_PICK;

/// `iid`'s digivolution-card count (cards under the top). 0 for an unknown iid.
fn dv_count(game: Board<'_>, iid: Iid) -> usize {
    game.instance(&iid)
        .map(|i| i.digivolution_len())
        .unwrap_or(0)
}

fn when_digivolving_trash3(ctx: &Ctx) -> RunResult {
    // Combined pool of opponent under-cards: (iid, stack_index, card).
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
    let want = u8::try_from(pool.len().min(3)).unwrap_or(3);
    let picks = ctx.choose_under_locations_prompt(
        &pool
            .iter()
            .map(|&(ref host, position, _)| (host.clone(), position))
            .collect::<Vec<_>>(),
        (want, want),
        &TRASH_PICK,
    )?;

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

fn when_attacking_unsuspend(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let my_count = dv_count(ctx.game, me.clone());
    // "If your opponent has NO Digimon with as many or more digivolution cards as this Digimon"
    // (Q2399: an empty opponent board satisfies this).
    let opp_has_ge = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .any(|iid| dv_count(ctx.game, iid) >= my_count);
    if opp_has_ge {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-029",
    name: "プレシオモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::PLESIOSAUR],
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
                "[When Digivolving] Trash any 3 digivolution cards from your opponent's Digimon.",
                "【進化時】相手のデジモンの進化元を選んで3枚破棄する。",
                "【進化時】選擇並廢除3張對方數碼寶貝的進化元卡。",
                "【进化时】选择并丢弃对方数码宝贝的3张进化源。",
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
                "[When Attacking][Once Per Turn] If your opponent has no Digimon with as many or more digivolution cards as this Digimon, unsuspend this Digimon.",
                "【アタック時】［ターンに1回］進化元の枚数がこのデジモン以上の相手のデジモンがいないなら、このデジモンをアクティブにする。",
                "【攻擊時】［每回合1次］若場上不存在對方進化元卡張數多於等於此數碼寶貝的數碼寶貝，此數碼寶貝置為活動狀態。",
                "【攻击时】[每回合1次]若对方场上不存在进化源张数与此数码宝贝进化源张数相同或更多的数码宝贝，则将此数码宝贝转换为活跃状态。",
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
                run: |ctx| when_digivolving_trash3(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_attacking_unsuspend(ctx),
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
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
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
    static U: CardDef = CardDef {
        number: "T-U",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LOW: CardDef = CardDef {
        number: "T-LOW",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: trash 3 digivolution cards across the opponent's Digimon (Q2398 split).
    #[test]
    fn when_digivolving_trashes_3() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP_TOP, &U]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT14-029".into()];
        g.players[0].deck = vec!["T-OTOP".into()];
        g.players[1]
            .battle
            .push(inst(20, &["T-U", "T-U", "T-U", "T-OTOP"])); // 3 dv-cards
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1, 2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let opp = e.committed().players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .unwrap()
            .clone();
        assert_eq!(
            opp.stack(),
            vec!["T-OTOP".to_string()],
            "all 3 dv-cards trashed"
        );
    }

    // [When Attacking]: when no opponent Digimon has ≥ this Digimon's dv-count, unsuspend self.
    #[test]
    fn when_attacking_unsuspends_when_opp_has_fewer_dv() {
        let reg = Registry::new(vec![&CARD, &OPP_TOP, &U, &LOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        // Plesiomon attacker with 2 dv-cards; the opponent's only Digimon has 0 (< 2).
        g.players[0]
            .battle
            .push(inst(1, &["T-U", "T-U", "BT14-029"]));
        g.players[1].battle.push(inst(20, &["T-OTOP"]));
        g.players[1].security = vec![SecCard::down("T-LOW".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Plesiomon unsuspended (opponent has no Digimon with ≥ its dv-count)"
        );
    }
}
