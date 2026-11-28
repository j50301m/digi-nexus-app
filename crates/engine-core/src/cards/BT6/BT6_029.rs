//! BT6-029 Azulongmon（チンロンモン） — Blue Digimon, Lv.6, DP 13000, play cost 13, Mega,
//! [Holy Dragon]/[Four Great Dragons]/[Four Sovereigns], Data.
//! Digivolve: Blue Lv.5: Cost 5.
//! Effect: [When Digivolving] Trash 1 digivolution card from the bottom of all of your opponent's
//!         Digimon. Then, gain 1 memory for each of your opponent's Digimon with no digivolution
//!         cards.
//!         [Your Turn] For each Digimon with no digivolution cards your opponent has in play, this
//!         Digimon gains ＜Security Attack +1＞. (This Digimon checks 1 additional security card.)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

/// [When Digivolving]: trash the bottom digivolution card of every opponent Digimon (step 1), then
/// gain 1 memory per opponent Digimon left with no digivolution cards (counted after the trash).
fn when_digivolving(ctx: &Ctx) -> RunResult {
    // Trash 1 from the bottom of every opponent Digimon (a bare one is a no-op — the top is never
    // trashed).
    let ops: Vec<Op> = Simultaneous::TrashDigivolution(DigivolutionTrash::Bottom {
        targets: ctx.all_digimons(Filter::opponent_digimon()),
        count: Declared::Fixed(1),
    })
    .into_ops();
    if ops.is_empty() {
        return Ok(Outcome::Nothing); // no opponent Digimon: nothing to trash, nothing to count
    }
    Ok(Outcome::then_sequence(ops, |ctx, _applied| {
        gain_memory_per_bare(ctx)
    }))
}

/// "Then, gain 1 memory for each of your opponent's Digimon with no digivolution cards" — counted
/// on the board as it stands when this step resolves.
fn gain_memory_per_bare(ctx: &Ctx) -> RunResult {
    let bare = ctx
        .all_digimons(Filter::opponent_digimon().max_digivolution_cards(0))
        .len();
    let delta = i32::try_from(bare).unwrap_or(i32::MAX);
    Ok(if delta > 0 {
        Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta,
        }])
    } else {
        Outcome::Nothing
    })
}
pub static CARD: CardDef = CardDef {
    number: "BT6-029",
    name: "チンロンモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
        cost: 5,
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
        crate::TypeTrait::HOLY_DRAGON,
        crate::TypeTrait::FOUR_GREAT_DRAGONS,
        crate::TypeTrait::FOUR_SOVEREIGNS,
    ],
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
            "[When Digivolving] Trash 1 digivolution card from the bottom of all of your opponent's Digimon. Then, gain 1 memory for each of your opponent's Digimon with no digivolution cards.",
            "【進化時】相手のデジモン全ての進化元を、下から1枚破棄する。その後、進化元を持たない相手のデジモン1体ごとにメモリーを+1する。",
            "【進化時】從最下面廢除對方全體數碼寶貝的進化元卡1張。之後，對方每有1隻未持有進化元的數碼寶貝，記憶體+1。",
            "【进化时】丢弃对方所有数码宝贝最下方的1张进化源。此后，对方场上每存在1只没有进化源的数码宝贝，内存值+1。",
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
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Counted {
            count: |pctx| {
                pctx.count_matching(InstanceFilter::opponent_digimon().max_digivolution_cards(0))
                    .nonzero()
            },
            grants: &[CountedModifier::SecurityAttack(1)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE5: CardDef = CardDef {
        number: "T-BLUE5",
        name: "Blue5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UNDER",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: two opponent Digimon — one with a digivolution card (ends with 0 after the
    // bottom-trash), one with none (already 0). Both end empty → gain 2 memory; the under-card is
    // trashed.
    #[test]
    fn when_digivolving_trashes_bottom_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &BLUE5, &OPP, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        // p0 digivolves Blue5 → Azulongmon.
        g.players[0].battle.push(inst(1, &["T-BLUE5"]));
        g.players[0].hand = vec!["BT6-029".into()];
        // Opponent: iid 10 = top + 1 digivolution card; iid 11 = bare top (already no digivolution).
        g.players[1].battle.push(inst(10, &["T-UNDER", "T-OPP"]));
        g.players[1].battle.push(inst(11, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // iid 10's bottom digivolution card (T-UNDER) was trashed → only its top remains.
        let i10 = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert_eq!(i10.stack(), vec!["T-OPP".to_string()]);
        // Both opponent Digimon end with no digivolution cards → +2 memory (digivolve cost 5 already
        // paid: started 5, paid 5 → 0, then +2 = 2 on p0's side).
        assert_eq!(
            c.memory, 2,
            "gained 1 memory per opponent with no digivolution cards"
        );
    }

    // One opponent Digimon's trash is BLOCKED (its stacked cards can't be trashed by the
    // opponent's effects — BT21-060 / Q4563), so it still has its digivolution card when the
    // "Then" clause counts. Only the genuinely bare one counts ⇒ +1 memory, not +2. (A guess that
    // every ≤2-card stack "ends empty" would have gained 2.)
    #[test]
    fn blocked_trash_does_not_count_toward_the_memory_gain() {
        let reg = Registry::new(vec![&CARD, &BLUE5, &OPP, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-BLUE5"]));
        g.players[0].hand = vec!["BT6-029".into()];
        let mut shielded = inst(10, &["T-UNDER", "T-OPP"]); // 1 digivolution card, shielded
        shielded.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DigivolutionTrashByEffects),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(shielded);
        g.players[1].battle.push(inst(11, &["T-OPP"])); // genuinely bare
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let i10 = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert_eq!(
            i10.stack().len(),
            2,
            "the trash was blocked — the digivolution card is still there"
        );
        // Started 5, paid the cost-5 digivolve → 0, then +1 for the ONE bare opponent Digimon.
        assert_eq!(
            c.memory, 1,
            "only the genuinely bare Digimon counted (the shielded one still has a card)"
        );
    }

    // [Your Turn] ＜Security Attack +N＞ scales with the opponent's no-digivolution Digimon count.
    #[test]
    fn your_turn_security_attack_scales() {
        let reg = Registry::new(vec![&CARD, &OPP, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT6-029"]));
        // Opponent: two bare Digimon (no digivolution) + one with a digivolution card.
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].battle.push(inst(11, &["T-OPP"]));
        g.players[1].battle.push(inst(12, &["T-UNDER", "T-OPP"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(2)),
            "+2 from the two opponent Digimon with no digivolution cards"
        );
        assert!(!crate::has_keyword(
            &g,
            &reg,
            1,
            Property::SecurityAttack(3)
        ));
        // On the opponent's turn the [Your Turn] gate closes.
        g.turn = 1;
        assert!(!crate::has_keyword(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1)
        ));
    }
}
