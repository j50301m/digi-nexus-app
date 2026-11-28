//! BT10-082 Beelzemon（ベルゼブモン） — Purple Digimon, Lv.6, DP 11000, play cost 11, Mega, Virus,
//! [Demon Lord]/[Xros Heart].
//! Digivolve: Purple 3 from Lv.5.
//! Special Digivolution Condition: [Digivolve] 3 from Lv.5 w/[Xros Heart] in traits.
//! Effect:
//!   [On Play][When Digivolving] You may trash the top 3 cards of your deck. Then, for every 10 cards
//!     in your trash, delete 1 of your opponent's level 4 or lower Digimon.
//! Inherited:
//!   [End of Attack][Once Per Turn] For every 10 cards in your trash, gain 1 memory.
//! Security: (none)
//!
//! - special digivolve line: a trait-conditional self-printed line `[Xros Heart]` Lv.5 cost 3,
//!   parallel to the printed purple line.
//! - effect[0] `[On Play][When Digivolving]` (M4 dual event = one `When::OnPlayOrDigivolving`
//!   box, single §15-14-1 trigger): optional "you may trash the top 3" (labeled yes/no, since it is a
//!   discrete "may"), then fix floor(actual trash / 10). Each deletion resolves before the next
//!   target is chosen; prevention does not exclude a surviving target from a later choice.
//! - inherited `[End of Attack][Once Per Turn]`: `floor(trash/10)` memory gain (0 = the OPT is NOT
//!   spent, since an `Outcome::Nothing` doesn't mark the use).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_082::DELETE_PROMPT;
use crate::decision::prompt::catalog::bt10_082::MILL_GATE;

fn played_or_digivolving(ctx: &Ctx) -> RunResult {
    let first = if ctx.game.deck_len(ctx.controller) > 0 && ctx.pick_yesno_prompt(&MILL_GATE)? {
        vec![Op::TrashTopDeck {
            player: ctx.controller,
            n: 3,
        }]
    } else {
        Vec::new()
    };
    if first.is_empty() {
        delete_each(ctx, ctx.game.trash_len(ctx.controller) / 10)
    } else {
        Ok(Outcome::then_sequence(first, |ctx, _| {
            delete_each(ctx, ctx.game.trash_len(ctx.controller) / 10)
        }))
    }
}

fn delete_each(ctx: &Ctx, remaining: usize) -> RunResult {
    if remaining == 0 {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_level(4),
        false,
        &DELETE_PROMPT,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Delete { iid }],
        move |ctx, _| delete_each(ctx, remaining - 1),
    ))
}

fn inherited_eoa_memory(ctx: &Ctx) -> RunResult {
    let k = (ctx.game.trash_len(ctx.controller) / 10) as i32;
    if k == 0 {
        return Ok(Outcome::Nothing); // 0 → don't spend the [Once Per Turn]
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: k,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-082",
    name: "ベルゼブモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // Special Digivolution Condition: [Digivolve] 3 from Lv.5 w/[Xros Heart] in traits.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["クロスハート"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DEMON_LORD, crate::TypeTrait::XROS_HEART],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Attack][Once Per Turn]",
                "【アタック終了時】[ターンに1回]",
                "【攻擊結束時】［每回合1次］",
                "【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Attack][Once Per Turn] For every 10 cards in your trash, gain 1 memory.",
                "【アタック終了時】[ターンに1回]自分のトラッシュ10枚ごとに、メモリー+1。",
                "【攻擊結束時】［每回合1次］我方廢卡區每有10張卡片，記憶體+1。",
                "【攻击结束时】[每回合1次]我方的废弃区中每有10张卡牌，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] You may trash the top 3 cards of your deck. Then, for every 10 cards in your trash, delete 1 of your opponent's level 4 or lower Digimon.",
                "【登場時】【進化時】自分のデッキの上から3枚破棄できる。その後、自分のトラッシュ10枚ごとに、Lv.4以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】可以從我方卡組最上面廢除3張卡片。之後，我方廢卡區每有10張卡片，消滅對方1隻Lv.4以下的數碼寶貝。",
                "【登场时】【进化时】可以丢弃我方卡组最上方的3张卡牌。此后，我方的废弃区中每有10张卡牌，消灭对方1只等级不高于Lv.4的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlayOrDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| played_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_eoa_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g
    }

    #[test]
    fn on_play_mills_then_deletes_per_ten() {
        // 18 in trash; mill 3 → 21 → floor(21/10) = 2 deletes of opp Lv≤4 Digimon.
        let reg = Registry::new(vec![&CARD, &OPP4, &OPP5, &FILLER]);
        let mut g = game();
        g.players[0].trash = vec!["T-FILL".into(); 18];
        g.players[0].deck = vec!["T-FILL".into(); 5];
        g.players[0].hand = vec!["BT10-082".into()];
        g.players[1].battle.push(on_field(10, "T-OPP4"));
        g.players[1].battle.push(on_field(11, "T-OPP4"));
        g.players[1].battle.push(on_field(12, "T-OPP5")); // Lv.5 — not a legal target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, max, .. } => {
                    assert_eq!(
                        e.game().players[0].trash.len(),
                        21,
                        "mill before deletion question"
                    );
                    let take = (max as usize).min(options.len());
                    e.answer_choice(Answer::Iids(options.into_iter().take(take).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10));
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 11));
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "the Lv.5 Digimon is untouched"
        );
    }

    // An inert security Option: no [Security] effect, no battle — the check just trashes it,
    // so the attack no longer wins outright (§1-2 would end the game before [End of Attack]).
    static SEC_INERT_TSEC082: CardDef = CardDef {
        number: "T-SEC082",
        name: "T-SEC082",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    #[test]
    fn inherited_end_of_attack_gains_memory_per_ten() {
        // Beelzemon buried under an attacker; 20 in trash → +2 memory at end of attack.
        let reg = Registry::new(vec![&CARD, &FILLER, &SEC_INERT_TSEC082]);
        let mut g = game();
        let mut atk = on_field(1, "T-FILL");
        *atk.stack_mut() = vec!["BT10-082".into(), "T-FILL".into()]; // Beelzemon as digivolution card
        g.players[0].battle.push(atk);
        g.players[0].trash = vec!["T-FILL".into(); 20];
        let before = crate::memory_from(&g, 0);
        g.players[1].security = vec!["T-SEC082".into()]; // keep the game undecided
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            crate::memory_from(e.committed(), 0) - before,
            2,
            "End of Attack gained floor(20/10)=2 memory"
        );
    }

    #[test]
    fn declining_mill_still_reoffers_a_prevented_target_for_each_ten() {
        static PROTECTED: CardDef = CardDef {
            number: "T-PROTECTED",
            name: "Protected",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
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
        let reg = Registry::new(vec![&CARD, &PROTECTED, &FILLER]);
        let mut g = game();
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].deck = vec![FILLER.number.into(); 3];
        g.players[0].trash = vec![FILLER.number.into(); 20];
        g.players[1].battle.push(on_field(10, PROTECTED.number));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(false)),
            StepResult::AwaitDecision
        );
        for n in 0..2 {
            let DecisionKind::ChooseDigimon { options, .. } = &e.decision().unwrap().kind else {
                panic!("delete question")
            };
            assert_eq!(options, &vec![10]);
            assert_eq!(e.game().players[0].trash.len(), 20);
            if n == 1 {
                e = Engine::restore(e.snapshot(), &reg);
            }
            assert_eq!(
                e.answer_choice(Answer::Iids(vec![10])),
                if n == 0 {
                    StepResult::AwaitDecision
                } else {
                    StepResult::Idle
                }
            );
        }
        assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 10));
        assert_eq!(e.committed().players[0].deck.len(), 3);
    }
}
