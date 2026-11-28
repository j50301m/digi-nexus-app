//! EX3-021 CrysPaledramon（クリスペイルドラモン） — Blue Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Dragonkin], Data, rarity U.
//! Digivolve: Blue Lv.4, cost 3.
//! Effect: [When Digivolving] Trash any 2 digivolution cards under 1 of your opponent's Digimon.
//!         Then, 1 of your opponent's Digimon with no digivolution cards can't attack or block until
//!         the end of your opponent's turn.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_021::RESTRICT_PICK;
use crate::decision::prompt::catalog::ex3_021::TRASH_TARGET;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // Step 1 — Any of the opponent's Digimon may be chosen, one without digivolution cards included (Q2007); the trash then simply does nothing.
    let trash_cands: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .collect();
    if let Some(target) = ctx
        .pick_from_iids_prompt(trash_cands, 1, 1, &TRASH_TARGET)?
        .first()
        .cloned()
    {
        // "any 2 digivolution cards" — the engine forces 2 when the pile holds 2 or more.
        ops.push(Op::TrashChosenDigivolution {
            iid: target,
            count: Declared::Fixed(2),
            digiburst: false,
            selected: None,
        });
    }
    // Step 2 runs on the board step 1 really left behind.
    if ops.is_empty() {
        return restrict_no_dvc(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _applied| {
        restrict_no_dvc(ctx)
    }))
}

/// "Then, 1 of your opponent's Digimon with no digivolution cards can't attack or block until the
/// end of your opponent's turn" — a DIFFERENT Digimon may be chosen (Q3392), and the count is read
/// after the trash, so the host step 1 stripped to zero qualifies.
fn restrict_no_dvc(ctx: &Ctx) -> RunResult {
    let no_dvc = ctx.all_digimons(Filter::opponent_digimon().max_digivolution_cards(0));
    let Some(iid) = ctx
        .pick_from_iids_prompt(no_dvc, 1, 1, &RESTRICT_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let dur = until_their_turn_end(ctx);
    Ok(Outcome::Sequence(vec![
        Op::Restrict {
            iid: iid.clone(),
            restriction: Restriction::Attack,
            duration: dur.clone(),
        },
        Op::Restrict {
            iid,
            restriction: Restriction::Block,
            duration: dur,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "EX3-021",
    name: "クリスペイルドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DRAGONKIN],
    effect_texts: &[EffectText {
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
            "[When Digivolving] Trash any 2 digivolution cards under 1 of your opponent's Digimon. Then, 1 of your opponent's Digimon with no digivolution cards can't attack or block until the end of your opponent's turn.",
            "【進化時】相手のデジモン1体の進化元を、選んで2枚破棄する。その後、次の相手のターン終了まで、進化元を持たない相手のデジモン1体はアタックとブロックができない。",
            "【進化時】選擇並廢除2張對方1隻數碼寶貝的進化元卡。之後，在下一個對方回合結束前，對方1隻未持有進化元的數碼寶貝不能攻擊和格擋。",
            "【进化时】选择并丢弃对方1只数码宝贝的2张进化源。此后，直到下个对方的回合结束为止，对方1只没有进化源的数码宝贝无法进行攻击和阻挡。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE4: CardDef = CardDef {
        number: "T-B4",
        name: "Base4",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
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
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        ..CardDef::EMPTY
    };
    // An opponent Digimon with NO digivolution cards (the step-2 restrict target).
    static NAKED: CardDef = CardDef {
        number: "T-NAK",
        name: "Nakedmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: trash 2 non-contiguous digivolution cards of one opponent Digimon (Q3393),
    // then restrict a DIFFERENT no-digivolution-cards opponent from attacking and blocking (Q3392).
    #[test]
    fn trashes_two_then_restricts_no_dvc() {
        let reg = Registry::new(vec![&CARD, &BASE4, &U, &TOP, &NAKED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle = vec![inst(1, &["T-B4"])]; // the Blue Lv.4 source
        g.players[0].hand = vec!["EX3-021".into()];
        g.players[0].deck = vec!["T-B4".into(); 2];
        // opp iid 9: 3 under-cards (T-U, T-U, T-U) + top T-TOP → trash the 1st and 3rd under-cards.
        g.players[1].battle = vec![
            inst(9, &["T-U", "T-U", "T-U", "T-TOP"]),
            inst(10, &["T-NAK"]), // no digivolution cards → the restrict target
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            let is_restrict = d
                .prompt
                .label
                .as_ref()
                .is_some_and(|l| l.en == RESTRICT_PICK.en);
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => {
                    let pick = if is_restrict { 10 } else { 9 };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                // Trash under-cards at stack indices 0 and 2 (1st and 3rd — non-contiguous, Q3393).
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 9)
            .expect("foe");
        // Two under-cards trashed (started 3 under + 1 top = 4 cards → 2 left).
        assert_eq!(
            foe.stack().len(),
            2,
            "2 of the 3 digivolution cards were trashed"
        );
        assert_eq!(c.players[1].trash.iter().filter(|x| *x == "T-U").count(), 2);
        // The no-dvc opponent (iid 10) can't attack or block.
        let mods = crate::collect_modifiers(c, &reg, 10);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Attack)),
            "can't attack"
        );
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Block)),
            "can't block"
        );
    }

    // The "Then" reads the POST-trash board: the opponent's ONLY Digimon is the one step 1 just
    // stripped to zero digivolution cards, so it is the step-2 candidate (§15-8-3-7).
    #[test]
    fn then_sees_the_digimon_its_own_trash_emptied() {
        let reg = Registry::new(vec![&CARD, &BASE4, &U, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle = vec![inst(1, &["T-B4"])];
        g.players[0].hand = vec!["EX3-021".into()];
        g.players[0].deck = vec!["T-B4".into(); 2];
        // The only opponent Digimon: exactly 2 under-cards, so trashing both leaves it at zero.
        g.players[1].battle = vec![inst(9, &["T-U", "T-U", "T-TOP"])];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut restrict_offered = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            let is_restrict = d
                .prompt
                .label
                .as_ref()
                .is_some_and(|l| l.en == RESTRICT_PICK.en);
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    if is_restrict {
                        restrict_offered = true;
                        assert_eq!(options, vec![9], "the stripped host is the candidate");
                    }
                    e.answer_choice(Answer::Iids(vec![9]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(restrict_offered, "the Then clause asked for a target");
        let c = e.committed();
        let mods = crate::collect_modifiers(c, &reg, 9);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Attack)),
            "the just-stripped Digimon can't attack"
        );
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Block)),
            "the just-stripped Digimon can't block"
        );
    }
}
