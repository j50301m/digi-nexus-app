//! BT19-011 WarGrowlmon ACE（メガログラウモンACE） — Red Digimon / Lv.5 / DP 8000 / play 5 / Ultimate / Virus / [Cyborg].
//! Digivolve: Red Lv.4: Cost 3.
//! Effect: {Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without
//!           paying the cost.)
//!         [On Play] [When Digivolving] Delete up to 3000 DP total worth of your opponent's Digimon.
//!           For each of your opponent's Digimon, add 2000 to this DP deletion effect's maximum. Then,
//!           for each Digimon this effect deleted, gain 1 memory.
//!         [Special Rule] ＜Overflow (-3)＞ (As this card moves from the field or under a card to an
//!           area other than those, lose 3 memory.)
//! Inherited: [All Turns] Add 3000 to this Digimon's DP deletion effects' maximums.
//! Security: (none)
//! Q&A:
//!   Q6016: even if this card is removed from the battle area during the 1st (delete) process, the
//!          "Then, … gain 1 memory" still resolves (an activated effect resolves fully).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_011::DELETE_PICK;

fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    // §16-26: a source must meet a printed requirement line (only the cost is waived).
    let sources = ctx.blast_digivolve_sources("BT19-011");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // "may digivolve" → OPTIONAL pick (0..=1); declining the sole hand counter declines it (ST15-12).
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

/// `[On Play]` / `[When Digivolving]`: sum-capped delete of opponent Digimon (N1 consumer), then
/// gain 1 memory per deleted.
fn delete_and_gain(ctx: &Ctx) -> RunResult {
    let opp_count = ctx.all_digimons(Filter::opponent_digimon()).len() as i32;
    // base 3000 + 2000 per opponent Digimon (the card's own "add to maximum") + the board's
    // DP-deletion-cap bonus (BT9 M1 inherited providers).
    let cap = CardNumber::new(3000_i32)
        .plus(CardNumber::new(opp_count).times(2000))
        .plus(ctx.dp_deletion_cap_bonus());
    let chosen =
        ctx.pick_digimons_sum_capped_prompt(Filter::opponent_digimon(), cap, &DELETE_PICK)?;
    if chosen.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let deletes: Vec<Op> = Simultaneous::Delete { targets: chosen }.into_ops();
    let p = ctx.controller;
    // "Then, for each Digimon this effect deleted, gain 1 memory." — the ACTUAL deletions.
    Ok(Outcome::then_sequence(deletes, move |_ctx, applied| {
        let deleted = applied.deleted_count();
        Ok(if deleted == 0 {
            Outcome::Nothing
        } else {
            Outcome::Sequence(vec![Op::GainMemory {
                player: p,
                delta: deleted as i32,
            }])
        })
    }))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-011",
    name: "メガログラウモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CYBORG],
    // §2-3-1-4: "ACE" is a name suffix, not part of the card name.
    also_named: &["メガログラウモン"],
    properties: &[Property::BlastDigivolve, Property::Overflow(3)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "[手札]【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the cost.)",
                "[手札]【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手牌］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Delete up to 3000 DP total worth of your opponent's Digimon. For each of your opponent's Digimon, add 2000 to this DP deletion effect's maximum. Then, for each Digimon this effect deleted, gain 1 memory.",
                "【登場時】【進化時】DP合計3000まで、相手のデジモンを消滅させる。相手のデジモン1体ごとに、このDP消滅効果の上限+2000。その後、この効果で消滅した1体ごとに、メモリー+1。",
                "【登場時】【進化時】消滅對方合計在DP值3000以內的數碼寶貝。對方每有1隻數碼寶貝，此DP消滅效果的上限+2000。之後，以此效果每消滅1隻，記憶體+1。",
                "【登场时】【进化时】消灭对方DP合计最高为3000的数码宝贝。对方的场上每存在1只数码宝贝，此DP消灭效果的上限+2000。此后，通过此效果每消灭1只，内存值+1。",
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
                run: |ctx| delete_and_gain(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_and_gain(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::DpDeletionCapBonus {
                amount: 3000,
                scope: DpDeletionCapScope::ThisDigimon,
            }],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SOURCE: CardDef = CardDef {
        number: "T-SRC",
        name: "グラウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static DP3000: CardDef = CardDef {
        number: "T-3K",
        name: "Threemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DP5000: CardDef = CardDef {
        number: "T-5K",
        name: "Fivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // effect[0] {Hand}[Counter] ＜Blast Digivolve＞: a legal Lv.4 source blast-digivolves into
    // WarGrowlmon ACE for free, during an opponent's attack.
    #[test]
    fn blast_digivolve_into_self() {
        let reg = Registry::new(vec![&CARD, &SOURCE, &DP3000, &DP5000]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — a counter window during their attack
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"])); // a Lv.4 red blast source
        g.players[0].hand = vec!["BT19-011".into()];
        g.players[0].deck = vec!["T-3K".into(); 2];
        g.players[1].battle.push(inst(10, &["T-5K"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        // §11-3-1: the counter window IS the declaration — take the only offer.
        r = e.answer_choice(Answer::Indices(vec![0]));
        let mut blasted = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    blasted = true;
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseDigimonSumCapped { .. } => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(blasted, "the blast source was offered");
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT19-011"),
            "blast-digivolved into WarGrowlmon ACE"
        );
    }

    // effect[1] [On Play]: same sum-capped delete body as [When Digivolving], driven by a direct
    // hand play (no digivolve source needed).
    #[test]
    fn on_play_sum_deletes_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &DP3000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT19-011".into()];
        g.players[1].battle.push(inst(10, &["T-3K"]));
        g.players[1].battle.push(inst(11, &["T-3K"]));
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimonSumCapped { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10, 11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 10 || i.iid == 11),
            "both 3000 foes deleted by [On Play]"
        );
        // before − play cost (5) + gained 2 memory for the 2 deletions.
        assert_eq!(
            c.memory,
            before - 5 + 2,
            "gained 1 memory per deleted Digimon (2)"
        );
    }

    // (Q3827's family): two chosen targets, one can't be deleted by effects — "for each
    // Digimon this effect deleted" counts the RESOLVED deletion only: +1 memory, not +2.
    #[test]
    fn memory_counts_only_the_digimon_actually_deleted() {
        static IMM3K: CardDef = CardDef {
            number: "T-IMM3K",
            name: "Immunethreemon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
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
        let reg = Registry::new(vec![&CARD, &DP3000, &IMM3K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT19-011".into()];
        g.players[1].battle.push(inst(10, &["T-3K"]));
        g.players[1].battle.push(inst(11, &["T-IMM3K"]));
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimonSumCapped { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10, 11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the plain 3000 was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the immune 3000 was chosen but survives"
        );
        assert_eq!(
            c.memory,
            before - 5 + 1,
            "+1 memory for the ONE Digimon actually deleted (not 2)"
        );
    }

    // [When Digivolving]: 2 opponent Digimon → maximum = 3000 + 2000×2 = 7000; delete a 3000 + a
    // 3000 (total 6000 ≤ 7000) and gain 2 memory. (The 5000 + 3000 = 8000 > 7000 would not fit.)
    #[test]
    fn digivolve_sum_deletes_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &SOURCE, &DP3000, &DP5000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"])); // source for digivolve
        g.players[0].hand = vec!["BT19-011".into()];
        g.players[0].deck = vec!["T-SRC".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-3K"]));
        g.players[1].battle.push(inst(11, &["T-3K"]));
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimonSumCapped { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10, 11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 10 || i.iid == 11),
            "both 3000 foes deleted"
        );
        // before − digivolve cost (3) + gained 2 memory for the 2 deletions.
        assert_eq!(
            c.memory,
            before - 3 + 2,
            "gained 1 memory per deleted Digimon (2)"
        );
    }

    // The maximum scales with opponent Digimon count: with a single 5000 foe, the maximum is
    // 3000 + 2000×1 = 5000, so the 5000 foe becomes deletable (it would NOT fit a flat 3000).
    #[test]
    fn maximum_scales_with_opponent_count() {
        let reg = Registry::new(vec![&CARD, &SOURCE, &DP5000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT19-011".into()];
        g.players[0].deck = vec!["T-SRC".into()];
        g.players[1].battle.push(inst(10, &["T-5K"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_5000 = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimonSumCapped { options, .. } => {
                    if options.contains(&10) {
                        saw_5000 = true;
                    }
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            saw_5000,
            "maximum 5000 (3000 + 2000×1) made the 5000 foe deletable"
        );
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the 5000 foe deleted"
        );
    }

    // ACE name alias + icons; inherited PROVIDER adds +3000 to the DP-deletion cap ALWAYS.
    #[test]
    fn icons_alias_and_inherited_always_3000() {
        let reg = Registry::new(vec![&CARD, &SOURCE]);
        let mut g = Game::new();
        g.next_iid = 30;
        assert!(
            crate::test_name_is(&CARD, "メガログラウモン"),
            "§2-3-1-4 alias"
        );
        assert!(CARD.properties.contains(&Property::Overflow(3)));
        assert!(CARD.properties.contains(&Property::BlastDigivolve));
        // Buried WarGrowlmon ACE → +3000 cap bonus regardless of memory.
        g.memory = 8; // >0 — the always-on bonus still applies (no gate)
        g.players[0].battle.push(inst(1, &["BT19-011", "T-SRC"]));
        let mods = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            mods.iter().any(|m| matches!(
                m,
                Modifier::DpDeletionCapBonus {
                    amount: 3000,
                    scope: DpDeletionCapScope::ThisDigimon
                }
            )),
            "inherited +3000 cap bonus always (no memory gate)"
        );
    }
    #[test]
    fn inherited_bonus_changes_which_digimon_is_deleted() {
        crate::persistent_test_support::assert_deletion_cap(&CARD, 3000);
    }
}
