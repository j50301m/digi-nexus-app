//! P-114 Diaboromon Ace（ディアボロモンACE） — digimon / black / play 6.
//! Level: 6; DP: 11000; Form: Mega; Attribute: Unknown; Traits: 種族不明.
//! Digivolve: [{"colors": ["black"], "cost": 3, "level": 5}].
//! Effect (en): {Hand}[Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without paying the cost.)[When Digivolving][When Attacking] You may play 1 [Diaboromon] Token without paying the cost. (Digimon/Cost 14/Lv. 6/White/Mega/Unidentified/Unknown/3000 DP)[All Turns][Once Per Turn] When an effect plays another Digimon, you may delete 1 of your opponent's play cost 3 or lower Digimon. For each of your [Diaboromon], add 2 to this effect's play cost maximum.
//! Effect (en): [Special Rule] ＜Overflow (-4)＞ (When this card would move from the battle area or under a card to another area, lose 4 memory.)
//! Effect (ja): {手札}【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）【進化時】【アタック時】「ディアボロモン」（デジモン・14コスト・Lv.6・白・究極体・不明・種族不明・DP3000）のトークン1体をコストを支払わずに登場できる。【お互いのターン】[ターンに1回]他のデジモンが効果で登場したとき、登場コスト3以下の相手のデジモン1体を消滅できる。自分の「ディアボロモン」1体ごとに、この効果の登場コスト上限+2。
//! Effect (ja): [特別ルール] ≪オーバーフロー《-4》≫（バトルエリアかカードの下から、それ以外の場所に送られる場合、メモリー-4）
//! Inherited (en): none
//! Inherited (ja): none
//! Security (en): none
//! Security (ja): none

use crate::card_query::catalog::p_114 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_114::*;
const TOKEN: &str = "BT22-Diaboromon-Token";
fn blast(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx
        .pick_from_iids_prompt(
            ctx.blast_digivolve_sources(CARD.number),
            0,
            1,
            &BLAST_DIGIVOLVE_PROMPT,
        )?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some(hand_index) = ctx.activating_hand_idx() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index,
        payment: Payment::WithoutPaying,
    }]))
}
fn token(ctx: &ActivationCtx) -> RunResult {
    if ctx.registry.get(TOKEN).is_none() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&TOKEN_GATE, |ctx| {
        Ok(Outcome::Sequence(vec![Op::CreateToken {
            player: ctx.controller,
            token: TOKEN.into(),
            count: 1,
        }]))
    })
    .map(|x| x.unwrap_or(Outcome::Nothing))
}
fn other_effect_play(ctx: &Ctx) -> bool {
    ctx.event
        .effect_plays()
        .any(|p| p.is_digimon && Some(p.iid.clone()) != ctx.self_iid)
}
fn delete(ctx: &ActivationCtx) -> RunResult {
    let count = ctx
        .all_digimons(Filter::your_digimon().matches_name(&query::DIABOROMON))
        .len();
    let count = i32::try_from(count).unwrap_or(i32::MAX);
    let cap = CardNumber::<i32>::new(3).plus(CardNumber::new(count).times(2));
    let candidates = ctx.all_digimons(Filter::opponent_digimon().max_play_cost(cap));
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DELETE_GATE, |ctx| {
        let Some(iid) = ctx
            .pick_from_iids_prompt(candidates, 1, 1, &DELETE_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
    })
    .map(|x| x.unwrap_or(Outcome::Nothing))
}
pub static CARD: CardDef = CardDef {
    number: "P-114",
    name: "ディアボロモンACE",
    also_named: &["ディアボロモン"],
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(6),
    form: Form::Mega,
    attribute: Attribute::Unknown,
    traits: &[TypeTrait::UNIDENTIFIED],
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    properties: &[Property::BlastDigivolve, Property::Overflow(4)],
    effect_texts: &[
        EffectText {
            passive: &[PassiveEffectRef::Property(0)],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand}[Counter]",
                "{手札}【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand}[Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without paying the cost.)",
                "{手札}【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手牌］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving][When Attacking]",
                "【進化時】【アタック時】",
                "【進化時】【攻擊時】",
                "【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[When Digivolving][When Attacking] You may play 1 [Diaboromon] Token without paying the cost. (Digimon/Cost 14/Lv. 6/White/Mega/Unidentified/Unknown/3000 DP)",
                "【進化時】【アタック時】「ディアボロモン」（デジモン・14コスト・Lv.6・白・究極体・不明・種族不明・DP3000）のトークン1体をコストを支払わずに登場できる。",
                "【進化時】【攻擊時】使1隻「超惡魔獸」（數碼寶貝・14消耗值・Lv.6・白・究極體・不明・種族不明・DP3000）的指示物不需耗費消耗值即可登場。",
                "【进化时】【攻击时】可以不支付费用登场1只“超恶魔兽”（数码宝贝·费用14·Lv.6·白·究极体·不明·种族不明·DP3000）的替代卡。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When an effect plays another Digimon, you may delete 1 of your opponent's play cost 3 or lower Digimon. For each of your [Diaboromon], add 2 to this effect's play cost maximum.",
                "【お互いのターン】[ターンに1回]他のデジモンが効果で登場したとき、登場コスト3以下の相手のデジモン1体を消滅できる。自分の「ディアボロモン」1体ごとに、この効果の登場コスト上限+2。",
                "【雙方回合】［每回合1次］其他數碼寶貝因效果登場時，可以消滅對方1隻登場消耗值3以下的數碼寶貝。我方每有1隻「超惡魔獸」，此效果的登場消耗值上限+2。",
                "【双方的回合】[每回合1次]当其它的数码宝贝通过效果登场时，可以消灭对方1只登场费用不高于3的数码宝贝。我方的场上每存在1只“超恶魔兽”，此效果的登场费用上限+2。",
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
                run: |ctx| blast(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| token(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayedByEffect,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(other_effect_play)),
                run: |ctx| delete(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};
#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::card_bt22_diaboromon_token::CARD as TOKEN_CARD;
    static FILL: CardDef = CardDef {
        number: "T535-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SOURCE: CardDef = CardDef {
        number: "T535-SOURCE",
        name: "Source",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Yellow,
            Color::Green,
            Color::Black,
            Color::Purple,
        ],
        level: CardNumber::new(5),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T535-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static COST8: CardDef = CardDef {
        number: "T535-COST8",
        name: "Cost8",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static NO_COST: CardDef = CardDef {
        number: "T535-NOCOST",
        name: "NoCost",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        ..CardDef::EMPTY
    };
    static PLAY: CardDef = CardDef {
        number: "T535-PLAY",
        name: "Play",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                    player: ctx.controller,
                    zone: Zone::Hand,
                    index: 0,
                    payment: Payment::WithoutPaying,
                    trigger_on_play: true,
                    then_grant: None,
                    enters_suspended: false,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD,
            &FILL,
            &SOURCE,
            &TAMER,
            &COST8,
            &NO_COST,
            &PLAY,
            &TOKEN_CARD,
        ])
    }

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|s| s.to_string()).collect())
    }
    fn base() -> Game {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 100;
        for p in &mut g.players {
            p.deck = vec![FILL.number.into(); 20];
            p.security = vec![FILL.number.into(); 5];
        }
        g
    }
    fn compare_run(left: &Engine<'_>, right: &Engine<'_>, r: &Registry) {
        assert_eq!(
            serde_json::to_value(left.snapshot()).unwrap(),
            serde_json::to_value(right.snapshot()).unwrap()
        );
        assert_eq!(left.decision(), right.decision());
        assert_eq!(left.events(), right.events());
        for seat in 0..2 {
            assert_eq!(
                serde_json::to_value(crate::player_view(left.game(), seat, r).unwrap()).unwrap(),
                serde_json::to_value(crate::player_view(right.game(), seat, r).unwrap()).unwrap()
            );
            assert_eq!(
                left.event_log().project(EventViewer::Seat(seat)),
                right.event_log().project(EventViewer::Seat(seat))
            );
            let l: Vec<_> = left
                .completed_steps()
                .iter()
                .map(|step| {
                    (
                        &step.action,
                        step.actor,
                        step.turn_count,
                        step.events.project(EventViewer::Seat(seat)),
                    )
                })
                .collect();
            let r: Vec<_> = right
                .completed_steps()
                .iter()
                .map(|step| {
                    (
                        &step.action,
                        step.actor,
                        step.turn_count,
                        step.events.project(EventViewer::Seat(seat)),
                    )
                })
                .collect();
            assert_eq!(l, r);
        }
    }
    fn assert_projection(e: &Engine<'_>, r: &Registry) {
        let save = serde_json::to_vec(&e.snapshot()).unwrap();
        let restored = Engine::restore(serde_json::from_slice(&save).unwrap(), r);
        assert_eq!(e.decision(), restored.decision());
        if e.decision().is_some() {
            assert_eq!(
                serde_json::to_value(e.events()).unwrap(),
                serde_json::to_value(restored.events()).unwrap()
            );
        } else {
            assert!(restored.events().is_empty());
        }
        for seat in 0..2 {
            if e.decision().is_some() {
                assert_eq!(
                    e.event_log().project(EventViewer::Seat(seat)),
                    restored.event_log().project(EventViewer::Seat(seat))
                );
            }
            assert_eq!(
                serde_json::to_value(crate::player_view(e.game(), seat, r).unwrap()).unwrap(),
                serde_json::to_value(crate::player_view(restored.game(), seat, r).unwrap())
                    .unwrap()
            );
        }
    }
    fn answer<'a>(e: &mut Engine<'a>, r: &'a Registry, raw: Answer) -> StepResult {
        assert_projection(e, r);
        let a = if matches!(raw, Answer::Optional(None)) {
            raw
        } else {
            e.decision().unwrap().kind.selected_answer(raw)
        };
        let save = serde_json::to_vec(&e.snapshot()).unwrap();
        let mut restored = Engine::restore(serde_json::from_slice(&save).unwrap(), r);
        let result = e.resume(a.clone());
        assert_eq!(restored.resume(a), result);
        assert_eq!(
            serde_json::to_value(e.snapshot()).unwrap(),
            serde_json::to_value(restored.snapshot()).unwrap()
        );
        assert_eq!(
            serde_json::to_value(e.events()).unwrap(),
            serde_json::to_value(restored.events()).unwrap()
        );
        compare_run(e, &restored, r);
        assert_projection(e, r);
        result
    }
    fn finish<'a>(e: &mut Engine<'a>, r: &'a Registry, mut step: StepResult) {
        for _ in 0..80 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let k = e.decision().unwrap().kind.clone();
            let raw = match k.selection_kind() {
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    common::greedy_role_answer(roles)
                }
                _ => crate::card_test_choices::first_complete_selection(&k),
            };
            step = answer(e, r, raw);
        }
        assert_eq!(step, StepResult::Idle);
        // Compare the completed action before checking an idle restore's intentionally empty feed.
        assert_projection(e, r);
    }
    fn act<'a>(e: &mut Engine<'a>, r: &'a Registry, a: Action) -> StepResult {
        assert!(
            crate::legal_actions(e.committed(), r).unwrap().contains(&a),
            "{a:?}"
        );
        let saved = serde_json::to_vec(&e.snapshot()).unwrap();
        let mut twin = Engine::restore(serde_json::from_slice(&saved).unwrap(), r);
        let result = e.act(a.clone());
        assert_eq!(twin.act(a), result);
        compare_run(e, &twin, r);
        result
    }
    fn present(g: &Game, n: &str) -> bool {
        g.players[0]
            .battle
            .iter()
            .any(|i| i.stack_top().is_some_and(|s| s == n))
    }

    #[test]
    fn token_real_entry_triggers_deletion_and_counts_toward_the_cost_cap() {
        let r = registry();
        assert!(query::DIABOROMON.matches(&r.read_registry().get(CARD.number).unwrap()));
        assert!(query::DIABOROMON.matches(&r.read_registry().get(TOKEN_CARD.number).unwrap()));
        let mut g = base();
        g.players[0].battle = vec![inst(1, &[SOURCE.number])];
        g.players[0].hand = vec![CARD.number.into()];
        g.players[1].battle = vec![inst(10, &[SOURCE.number])];
        let mut e = Engine::new(g, &r);
        let step = act(
            &mut e,
            &r,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        finish(&mut e, &r, step);
        assert!(
            e.committed().players[1].battle.is_empty(),
            "ACE plus new token raises cap from3 to7"
        );
        assert!(present(e.committed(), TOKEN_CARD.number));
        assert_eq!(e.committed().memory, 7);
        assert!(
            e.events()
                .iter()
                .any(|x| matches!(x, ClientEvent::Played { .. }))
        );
    }
    #[test]
    fn eight_and_missing_cost_are_outside_the_two_diaboromon_cap() {
        let r = registry();
        for opponent in [COST8.number, NO_COST.number] {
            let mut g = base();
            g.players[0].battle = vec![inst(1, &[CARD.number])];
            g.players[1].battle = vec![inst(2, &[opponent])];
            let mut e = Engine::new(g, &r);
            let step = act(
                &mut e,
                &r,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                },
            );
            finish(&mut e, &r, step);
            assert_eq!(e.committed().players[1].battle.len(), 1);
            assert!(present(e.committed(), TOKEN_CARD.number));
        }
    }
    #[test]
    fn ordinary_play_does_not_trigger_but_an_opposing_effect_play_does() {
        let r = registry();
        for effect in [false, true] {
            let mut g = base();
            g.turn = 1;
            g.memory = -10;
            g.players[0].battle = vec![inst(1, &[CARD.number])];
            g.players[1].battle = vec![inst(2, &[FILL.number])];
            g.players[1].hand = if effect {
                vec![PLAY.number.into(), FILL.number.into()]
            } else {
                vec![FILL.number.into()]
            };
            let mut e = Engine::new(g, &r);
            let step = act(
                &mut e,
                &r,
                if effect {
                    Action::UseOption {
                        player: 1,
                        hand_idx: 0,
                    }
                } else {
                    Action::PlayFromHand { player: 1, idx: 0 }
                },
            );
            finish(&mut e, &r, step);
            assert_eq!(
                e.committed().players[1].battle.len(),
                if effect { 1 } else { 2 }
            );
        }
    }
    #[test]
    fn rejected_token_creates_no_entry_and_actual_battle_leave_pays_overflow_four() {
        let r = registry();
        let mut g = base();
        g.players[0].battle = vec![inst(1, &[CARD.number])];
        g.players[1].battle = vec![inst(2, &[SOURCE.number]).with_suspended(true)];
        let mut e = Engine::new(g, &r);
        let step = act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            },
        );
        assert_eq!(step, StepResult::AwaitDecision);
        let step = answer(&mut e, &r, Answer::Optional(None));
        finish(&mut e, &r, step);
        assert!(!present(e.committed(), TOKEN_CARD.number));
        assert!(!present(e.committed(), CARD.number));
        assert_eq!(e.committed().memory, 6);
    }

    #[test]
    fn printed_fields_and_all_formal_boxes_match_current_authority() {
        assert_eq!(CARD.number, "P-114");
        assert_eq!(CARD.name, "ディアボロモンACE");
        assert_eq!(CARD.card_type, CardType::Digimon);
        assert_eq!(CARD.colors, &[Color::Black]);
        assert_eq!(CARD.play_cost, CardNumber::new(6));
        assert_eq!(CARD.level, CardNumber::new(6));
        assert_eq!(CARD.dp, CardNumber::new(11000));
        assert_eq!(CARD.form.as_trait(), Form::Mega.as_trait());
        assert_eq!(CARD.attribute.as_trait(), Attribute::Unknown.as_trait());
        assert_eq!(CARD.traits, &[TypeTrait::UNIDENTIFIED]);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.level == Some(5) && r.cost == 3)
        );
        assert_eq!(CARD.effect_texts.len(), 3);
        let b = CARD.effect_texts.iter().find(|b| b.id == "main-1").unwrap();
        assert_eq!(b.registrations, &[0]);
        assert_eq!(b.passive, &[PassiveEffectRef::Property(0)]);
        let b = CARD.effect_texts.iter().find(|b| b.id == "main-2").unwrap();
        assert_eq!(b.registrations, &[1]);
        assert!(b.passive.is_empty());
        let b = CARD.effect_texts.iter().find(|b| b.id == "main-3").unwrap();
        assert_eq!(b.registrations, &[2]);
        assert!(b.passive.is_empty());
    }
    #[test]
    fn two_effect_plays_in_one_turn_only_delete_once_and_self_play_is_excluded() {
        let r = registry();
        let mut g = base();
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle = vec![inst(1, &[CARD.number])];
        g.players[1].battle = vec![inst(2, &[FILL.number]), inst(3, &[FILL.number])];
        g.players[1].hand = vec![
            PLAY.number.into(),
            FILL.number.into(),
            PLAY.number.into(),
            FILL.number.into(),
        ];
        let mut e = Engine::new(g, &r);
        for _ in 0..2 {
            let step = act(
                &mut e,
                &r,
                Action::UseOption {
                    player: 1,
                    hand_idx: 0,
                },
            );
            finish(&mut e, &r, step);
        }
        assert_eq!(
            e.committed().players[1].battle.len(),
            3,
            "four entries minus one actual deletion"
        );
        let mut g = base();
        g.players[0].battle = vec![inst(1, &[FILL.number])];
        g.players[0].hand = vec![PLAY.number.into(), CARD.number.into()];
        g.players[1].battle = vec![inst(2, &[FILL.number])];
        let mut e = Engine::new(g, &r);
        let step = act(
            &mut e,
            &r,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
        );
        finish(&mut e, &r, step);
        assert!(present(e.committed(), CARD.number));
        assert_eq!(
            e.committed().players[1].battle.len(),
            1,
            "its own effect-play is not another Digimon"
        );
    }
    #[test]
    fn real_counter_blast_evolves_free_and_token_still_has_full_printed_shape() {
        let r = registry();
        let mut g = base();
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle = vec![inst(1, &[SOURCE.number])];
        g.players[0].hand = vec![CARD.number.into()];
        g.players[1].battle = vec![inst(2, &[COST8.number])];
        let mut e = Engine::new(g, &r);
        let step = act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Player,
            },
        );
        finish(&mut e, &r, step);
        assert!(present(e.committed(), CARD.number));
        assert!(present(e.committed(), TOKEN_CARD.number));
        assert_eq!(e.committed().memory, -10);
        assert_eq!(TOKEN_CARD.form.as_trait(), Form::Mega.as_trait());
        assert_eq!(
            TOKEN_CARD.attribute.as_trait(),
            Attribute::Unknown.as_trait()
        );
        assert_eq!(TOKEN_CARD.level, 6);
        assert_eq!(TOKEN_CARD.dp, 3000);
        assert_eq!(TOKEN_CARD.play_cost, 14);
        assert!(TOKEN_CARD.token);
    }
    #[test]
    fn ace_suffix_is_not_part_of_the_rules_name() {
        let r = registry();
        let base = NameRef::test_exact("ディアボロモン");
        let printed = r.read_registry().get(CARD.number).unwrap();
        assert!(base.matches(&printed));
        assert_eq!(CARD.name, "ディアボロモンACE");
    }
}
