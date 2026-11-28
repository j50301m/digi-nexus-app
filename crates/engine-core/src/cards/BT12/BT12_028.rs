//! BT12-028 Paildramon（パイルドラモン） — Blue/Green Digimon, Lv.5, DP 8000, play cost 8, Ultimate, [Dragonkin], Free.
//! Digivolve: Blue/Green Lv.4: Cost 4.
//! Special Digivolution Condition: [DNA Digivolve] 0 from blue Lv.4 + green Lv.4.
//!   Digivolve unsuspended with the 2 specified Digimon stacked on top of each other.
//! Effect: [When Digivolving] Trash the top 3 digivolution cards of all of your opponent's Digimon.
//!         Then, if DNA digivolving, 2 of your opponent's Digimon with no digivolution cards can't
//!         attack until the end of your opponent's turn.
//! Inherited: [End of Attack] If this Digimon has [Imperialdramon] in its name or the [Free] trait,
//!            gain 1 memory.
//! Security: (none)
//!
//! - digivolve: "Blue/Green Lv.4 cost 4" = two single-colour lines + the `dna` "blue Lv.4 + green Lv.4"
//!   (cost 0).
//!
//! - inherited box `[End of Attack]`: +1 memory if the carrier's top name contains [Imperialdramon]
//!   OR it has the [Free] trait.
//!
//! References: §15-8-3-7.

use crate::card_query::catalog::bt12_028 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_028::CANT_ATTACK_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    // "Trash the top 3 digivolution cards of ALL of your opponent's Digimon" — mass, no pick.
    let ops: Vec<Op> = Simultaneous::TrashDigivolution(DigivolutionTrash::Top {
        targets: ctx.all_digimons(Filter::opponent_digimon()),
        count: 3,
    })
    .into_ops();
    if ops.is_empty() {
        return Ok(Outcome::Nothing); // no opponent Digimon to trash from or to restrict
    }
    Ok(Outcome::then_sequence(ops, |ctx, _applied| {
        then_cant_attack(ctx)
    }))
}

/// "Then, if DNA digivolving, 2 of your opponent's Digimon with no digivolution cards can't attack
/// until your next turn." — the pool is read on the POST-trash board (§15-8-3-7): a Digimon step 1
/// really emptied qualifies, one whose trash was blocked keeps its cards and does not.
fn then_cant_attack(ctx: &Ctx) -> RunResult {
    if !matches!(ctx.event.clone(), Event::Digivolved { dna: true, .. }) {
        return Ok(Outcome::Nothing);
    }
    let cands = ctx.all_digimons(Filter::opponent_digimon().max_digivolution_cards(0));
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let want = 2.min(cands.len()) as u8;
    let chosen = ctx.pick_from_iids_prompt(cands, want, want, &CANT_ATTACK_PICK)?;
    let ops: Vec<Op> = Simultaneous::Restrict {
        targets: chosen,
        restriction: Restriction::Attack,
        duration: Duration::UntilNextTurn,
    }
    .into_ops();
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

fn inherited_end_of_attack(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // §2-3-2: [Free] is the attribute cell, which is a trait like the type cell — `base_traits` answers it.
    let imp_or_free = top_card_def(ctx.game, ctx.registry, me).is_some_and(|d| {
        d.matches_name(&query::NAME_CONTAINS_1)
            || crate::card_query::catalog::bt12_028::TRAIT_EXACT_1.matches(&d)
    });
    if !imp_or_free {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-028",
    name: "パイルドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Green],
    attribute: Attribute::Free,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Blue),
            level: Some(4),
        },
        right: DnaSourceSpec {
            color: Some(Color::Green),
            level: Some(4),
        },
        cost: 0,
    }],
    traits: &[crate::TypeTrait::DRAGONKIN],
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
                "[When Digivolving] Trash the top 3 digivolution cards of all of your opponent's Digimon. Then, if DNA digivolving, 2 of your opponent's Digimon with no digivolution cards can't attack until the end of your opponent's turn.",
                "【進化時】相手のデジモン全ての進化元を上から3枚破棄する。その後、ジョグレス進化していたとき、次の相手のターン終了まで、進化元を持たない相手のデジモン2体はアタックできない。",
                "【進化時】從最上面廢除對方全數數碼寶貝的進化元卡3張。之後，合體進化時，在下一個對方回合結束前，對方2隻未持有進化元的數碼寶貝無法攻擊。",
                "【进化时】丢弃对方所有数码宝贝最上方的3张进化源。此后，当进行了合步进化时，直到下个对方的回合结束为止，对方2只没有进化源的数码宝贝无法攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Attack]",
                "【アタック終了時】",
                "【攻擊結束時】",
                "【攻击结束时】",
            )),
            text: PromptText::new(
                "[End of Attack] If this Digimon has [Imperialdramon] in its name or the [Free] trait, gain 1 memory.",
                "【アタック終了時】このデジモンが名称に「インペリアルドラモン」を含むか特徴に「フリー」を持つとき、メモリー+1。",
                "【攻擊結束時】此數碼寶貝在名稱包含「帝皇龍甲獸」或擁有「自由種」特徵時，記憶體+1。",
                "【攻击结束时】当此数码宝贝的名称中包含“帝皇龙甲兽”或拥有“自由”特征时，内存值+1。",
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
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_end_of_attack(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE4: CardDef = CardDef {
        number: "T-B4",
        name: "Blue4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static GREEN4: CardDef = CardDef {
        number: "T-G4",
        name: "Green4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE_NO_UNDER: CardDef = CardDef {
        number: "T-FNU",
        name: "FoeNoUndermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE_TOP: CardDef = CardDef {
        number: "T-FT",
        name: "FoeTopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE_UND: CardDef = CardDef {
        number: "T-FU",
        name: "FoeUndmon",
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

    // DNA digivolve: trash top-3 dv-cards of all opp, then a no-undercard opponent can't attack.
    #[test]
    fn dna_trashes_top3_and_restricts_attack() {
        let reg = Registry::new(vec![
            &CARD,
            &BLUE4,
            &GREEN4,
            &FOE_NO_UNDER,
            &FOE_TOP,
            &FOE_UND,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-B4"])); // blue Lv.4 source
        g.players[0].battle.push(inst(2, &["T-G4"])); // green Lv.4 source
        g.players[0].hand = vec!["BT12-028".into()];
        g.players[0].deck = vec!["T-B4".into()];
        // Opponent: one with NO under-cards (iid 10), one with 4 under-cards → 1 left after trash-3 (iid 11).
        g.players[1].battle.push(inst(10, &["T-FNU"]));
        g.players[1]
            .battle
            .push(inst(11, &["T-FU", "T-FU", "T-FU", "T-FU", "T-FT"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    // Only iid 10 has no under-cards (iid 11 keeps 1 under-card after trash-3).
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the no-undercard foe"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // iid 11: top-3 dv-cards trashed → only T-FU + T-FT remain (had 4 under + top = 5).
        let foe11 = c.players[1].battle.iter().find(|i| i.iid == 11).unwrap();
        assert_eq!(foe11.stack().len(), 2, "top-3 dv-cards trashed (5 → 2)");
        // iid 10 can't attack.
        assert!(
            crate::find_instance(c, 10).is_some(),
            "iid 10 still on field"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 10)
                .iter()
                .any(|m| matches!(m, Modifier::Restrict(Restriction::Attack))),
            "the no-undercard foe can't attack"
        );
    }

    // Inherited [End of Attack]: an [Imperialdramon]-named attacker gains 1 memory at end of attack.
    #[test]
    fn inherited_end_of_attack_gains_memory_for_imperialdramon() {
        static IMP: CardDef = CardDef {
            number: "T-IMP",
            name: "インペリアルドラモン",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &IMP, &FOE_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 50;
        // Imperialdramon over Paildramon → its inherited [End of Attack] box is live.
        g.players[0].battle.push(inst(1, &["BT12-028", "T-IMP"]));
        g.players[1].security = vec!["T-FT".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            crate::memory_from(e.committed(), 0) - before >= 1,
            "Imperialdramon attacker gained 1 memory at end of attack"
        );
    }

    // The [Free] branch: an attacker carrying the §2-6 Free ATTRIBUTE (no "Free" digi-type, no
    // Imperialdramon name) also gains the memory — a trait-only predicate whiffs on it.
    #[test]
    fn inherited_end_of_attack_gains_memory_for_free_attribute() {
        static FREE_HOST: CardDef = CardDef {
            number: "T-FRH",
            name: "Freehostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            attribute: Attribute::Free,
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FREE_HOST, &FOE_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT12-028", "T-FRH"]));
        g.players[1].security = vec!["T-FT".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            crate::memory_from(e.committed(), 0) - before >= 1,
            "Free-ATTRIBUTE attacker gained 1 memory at end of attack"
        );
    }
}
