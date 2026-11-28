//! BT17-018 Gallantmon: Crimson Mode ACE（デュークモン：クリムゾンモードACE） — digimon / red / Lv.7 / DP 15000 / play 8 / Mega / Virus / [Holy Warrior].
//! Digivolve: colors red; cost 5; level 6.
//! Effect: [特殊進化] 〔進化〕名称に「デュークモン」を含むLv.6:コスト4
//! ［手札］【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）【登場時】【進化時】DP合計15000まで、相手のデジモンを消滅させる。【アタック時】[ターンに1回]お互いのトラッシュ合計10枚ごとに、相手のセキュリティを上から1枚破棄する。
//! [特別ルール] ≪オーバーフロー《-5》≫（バトルエリアかカードの下から、それ以外の場所に送られる場合、メモリー-5）
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_018::DELETE_PICK;

fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("BT17-018");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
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

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    // "Delete up to 15000 DP total worth of your opponent's Digimon." (mass pick, label only, §15-1.)
    let chosen = ctx.pick_digimons_sum_capped_prompt(
        Filter::opponent_digimon(),
        CardNumber::new(15000_i32).plus(ctx.dp_deletion_cap_bonus()),
        &DELETE_PICK,
    )?;
    if chosen.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(
        Simultaneous::Delete { targets: chosen }.into_ops(),
    ))
}

fn when_attacking_trash_security(ctx: &Ctx) -> RunResult {
    // Q2747: N = ⌊(your trash + opponent trash) / 10⌋ — the COMBINED total.
    let p = ctx.controller;
    let opp = 1 - p;
    let total = ctx.game.trash_len(p) + ctx.game.trash_len(opp);
    let n = (total / 10) as u8;
    if n == 0 {
        return Ok(Outcome::Nothing);
    }
    // Cap at the opponent's actual security size (an over-count is a no-op, but keep it tidy).
    let avail = ctx.game.security_len(opp) as u8;
    let n = n.min(avail);
    if n == 0 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: opp,
        n,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-018",
    name: "デュークモン：クリムゾンモードACE",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.6 w/[Gallantmon] in name: Cost 4
        DigivolveReq {
            level: Some(6),
            cost: 4,
            name: Some("デュークモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::HOLY_WARRIOR],
    // §2-3-1-4: "ACE" is a name suffix — match "Gallantmon: Crimson Mode" too.
    also_named: &["デュークモン：クリムゾンモード"],
    properties: &[Property::BlastDigivolve, Property::Overflow(5)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Hand] [Counter]",
                "［手札］【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "[Hand] [Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without paying the cost.)",
                "［手札］【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手牌］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Delete up to 15000 DP total worth of your opponent's Digimon.",
                "【登場時】【進化時】DP合計15000まで、相手のデジモンを消滅させる。",
                "【登場時】【進化時】消滅對方合計在DP值15000以內的數碼寶貝。",
                "【登场时】【进化时】消灭对方DP合计最高为15000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] For every 10 total cards in both players' trashes, trash the top card of your opponent's security stack.",
                "【アタック時】[ターンに1回]お互いのトラッシュ合計10枚ごとに、相手のセキュリティを上から1枚破棄する。",
                "【攻擊時】［每回合1次］雙方的廢卡區合計每有10張卡片，從對方安全區最上面廢除1張卡片。",
                "【攻击时】[每回合1次]双方的废弃区中合计每有10张卡牌，丢弃对方安防区最上方的1张卡牌。",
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
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                run: |ctx| when_attacking_trash_security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GALLANTMON6: CardDef = CardDef {
        number: "T-GAL6",
        name: "デュークモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static FOE7K: CardDef = CardDef {
        number: "T-F7",
        name: "Foe7mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE8K: CardDef = CardDef {
        number: "T-F8",
        name: "Foe8mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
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

    #[test]
    fn icons_alias_and_special_line() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT17-018"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::BlastDigivolve),
            "＜Blast Digivolve＞"
        );
        assert!(
            crate::test_name_is(&CARD, "デュークモン：クリムゾンモード"),
            "ACE-stripped alias"
        );
        assert!(
            crate::test_name_is(&CARD, "デュークモン：クリムゾンモードACE"),
            "printed name"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("デュークモン") && r.cost == 4 && r.level == Some(6))
        );
    }

    // [On Play]/[When Digivolving]: delete up to 15000 DP total → 7000 + 8000 = 15000 (both fit).
    #[test]
    fn digivolving_deletes_up_to_15000_total() {
        let reg = Registry::new(vec![&CARD, &GALLANTMON6, &FOE7K, &FOE8K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-GAL6"])); // a [Gallantmon] Lv.6 source (cost 4 line)
        g.players[0].hand = vec!["BT17-018".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-F7"])); // 7000
        g.players[1].battle.push(inst(11, &["T-F8"])); // 8000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // Both digivolve lines (Red Lv.6: 5 / Lv.6 w/[Gallantmon]: 4) accept the source → a
                // line-choice `ChooseMode`; pick line 0 (either is fine for this delete test).
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                // The delete is a sum-capped mass pick (`ChooseDigimonSumCapped`, NOT `ChooseDigimon`).
                DecisionKind::ChooseDigimonSumCapped { options, .. } => {
                    // pick both (7000 + 8000 = 15000 ≤ 15000)
                    let pick: Vec<crate::Iid> = options
                        .into_iter()
                        .filter(|i| *i == 10 || *i == 11)
                        .collect();
                    e.answer_choice(Answer::Iids(pick))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 10 || i.iid == 11),
            "both ≤15000-total deleted"
        );
    }

    // box1 [On Play] (same body as box2 [When Digivolving], but via a normal hand play): delete up
    // to 15000 DP total → 7000 + 8000 = 15000 (both fit).
    #[test]
    fn on_play_deletes_up_to_15000_total() {
        let reg = Registry::new(vec![&CARD, &FOE7K, &FOE8K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT17-018".into()];
        g.players[1].battle.push(inst(10, &["T-F7"])); // 7000
        g.players[1].battle.push(inst(11, &["T-F8"])); // 8000
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![10, 11])],
        );
        let c = e.committed();
        assert!(
            !c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 10 || i.iid == 11),
            "both ≤15000-total deleted"
        );
    }

    // [When Attacking]: combined trashes 12 + 8 = 20 → ⌊20/10⌋ = 2 opponent security cards trashed (Q2747).
    #[test]
    fn when_attacking_trashes_per_ten_combined() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT17-018"]));
        g.players[0].trash = vec!["T-FILL".into(); 12]; // your trash 12
        g.players[1].trash = vec!["T-FILL".into(); 8]; // opp trash 8 → combined 20 → N = 2
        g.players[1].security = vec![SecCard::down("T-FILL".into()); 5];
        // Attack a SUSPENDED opponent Digimon (not the player) so the [When Attacking] trigger fires
        // WITHOUT a security check also consuming a card — isolating the per-ten trash to exactly 2.
        let mut foe = inst(10, &["T-FILL"]);
        foe.suspended = true;
        g.players[1].battle.push(foe);
        let before = g.players[1].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            before - 2,
            "⌊(12+8)/10⌋ = 2 security trashed (Q2747)"
        );
    }

    // [When Attacking]: combined 9 → ⌊9/10⌋ = 0 → no security trashed.
    #[test]
    fn under_ten_combined_no_trash() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT17-018"]));
        g.players[0].trash = vec!["T-FILL".into(); 5];
        g.players[1].trash = vec!["T-FILL".into(); 4]; // combined 9 → N = 0
        g.players[1].security = vec![SecCard::down("T-FILL".into()); 3];
        // Attack a SUSPENDED opponent Digimon (not the player) so no security check consumes a card —
        // isolating "combined < 10 ⇒ the [When Attacking] effect trashes nothing".
        let mut foe = inst(10, &["T-FILL"]);
        foe.suspended = true;
        g.players[1].battle.push(foe);
        let before = g.players[1].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().players[1].security.len(),
            before,
            "combined < 10 → no trash"
        );
    }

    // {Hand}[Counter] ＜Blast Digivolve＞: a legal source blasts into this card for free.
    #[test]
    fn hand_counter_blast_digivolve() {
        let reg = Registry::new(vec![&CARD, &GALLANTMON6, &FILL]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn → the counter window opens when they attack
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-GAL6"])); // the blast source (Lv.6 [Gallantmon])
        g.players[0].hand = vec!["BT17-018".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(inst(20, &["T-FILL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        // §11-3-1: the counter window IS the declaration — take the only offer.
        r = e.answer_choice(Answer::Indices(vec![0]));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { labels, .. }
                    if e.decision().unwrap().prompt.intent == PickIntent::DigivolveCost =>
                {
                    let selected = labels
                        .iter()
                        .position(|label| label.en.contains("Gallantmon"))
                        .expect("the original printed condition is offered");
                    e.answer_choice(Answer::Number(selected as i32))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1])) // blast source = iid 1
                }
                // The blast's mandatory deletion removes the attacking Digimon.
                DecisionKind::ChooseDigimonSumCapped { .. } => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(
            r,
            StepResult::Idle,
            "the complete counter and attack resolved"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT17-018")),
            "blast-digivolved into Gallantmon: Crimson Mode ACE"
        );
    }
}
