//! P-191 Apollomon ACE / アポロモンACE — digimon; yellow,red.
//! Lv: 6; DP: 12000; play cost: 7; form: Mega; attribute: Vaccine.
//! Traits: 神人型/オリンポス十二神/ライトファング.
//! Digivolve: [{"colors": ["yellow", "red"], "cost": 4, "level": 5}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.5 w/[Light Fang]/[Night Claw] trait: Cost 3
//! effect (en): {Hand} [Counter] ＜Blast Digivolve＞[On Play] [When Digivolving] To 1 of your opponent’s Digimon, give -4000 DP for the turn for each of your Digimon with the [Olympos XII] trait. Then, delete up to 7000 DP total worth of their Digimon.[End of Your Turn] 2 of your Digimon may DNA digivolve into [GraceNovamon] in the hand. Then, 1 of your Digimon may attack.
//! effect (en): [Special Rule] ＜Overflow (-4)＞ (As this card moves from the field or under a card to an area other than those, lose 4 memory.)
//! inherited_effect (en): [End of Your Turn] [Once Per Turn] 1 of your Digimon may attack.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴に「ライトファング」/「ナイトクロウ」を持つLv.5:コスト3
//! effect (ja): {手札}【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）【登場時】【進化時】ターン終了まで、相手のデジモン1体を特徴に「オリンポス十二神」を持つ自分のデジモン1体ごとに、DP-4000。その後、DP合計7000まで、相手のデジモンを消滅させる。【自分のターン終了時】自分のデジモン2体で手札の「グレイスノヴァモン」にジョグレス進化できる。その後、自分のデジモン1体でアタックできる。
//! effect (ja): [特別ルール] ≪オーバーフロー《-4》≫（エリアかカードの下から、それ以外の場所に送られる場合、メモリー-4）
//! inherited_effect (ja): 【自分のターン終了時】[ターンに1回]自分のデジモン1体でアタックできる。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「光之牙」/「夜之鴉」特徵Lv.5:消耗值3｛手牌｝【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）【登場時】【進化時】在回合結束前，我方每有1隻擁有「奧林匹斯十二神族」特徵的數碼寶貝，對方1隻數碼寶貝的DP值-4000。之後，消滅對方合計在DP值7000以內的數碼寶貝。【我方回合結束時】可將我方2隻數碼寶貝合體進化成手牌中的「優雅新星獸」。之後，可以使用我方1隻數碼寶貝進行攻擊。
//! inherited_effect (zh-Hant): 《數據溢位《-4》》（若從區域或卡片下面被送到其他的場域時，記憶體-4）【我方回合結束時】［每回合1次］可以使用我方1隻數碼寶貝進行攻擊。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“光之牙”/“夜之爪”特征的Lv.5：费用3
//! effect (zh-Hans): {手牌}【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）
//! effect (zh-Hans): 【登场时】【进化时】直到回合结束为止，我方场上每存在1只拥有“奥林匹斯十二神族”特征的数码宝贝，对方1只数码宝贝的DP-4000。此后，消灭对方DP合计最高为7000的数码宝贝。
//! effect (zh-Hans): 【我方的回合结束时】可以将我方2只数码宝贝合步进化成手牌中的“优雅新星兽”。此后，可以用我方的1只数码宝贝进行攻击。
//! inherited_effect (zh-Hans): 【我方的回合结束时】[每回合1次]可以用我方的1只数码宝贝进行攻击。
//! inherited_effect (zh-Hans): 《溢出<-4>》（若从区域或卡牌的下方，被送到除此以外的场所的场合，则内存值-4）
//! security_effect (zh-Hans): none
//! Q&A: Q4980, Q4981, Q4982, Q4983, Q4984, Q4985, Q4986.

use crate::card_query::catalog::p_191 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_191::*;

fn blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources(CARD.number);
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_DIGIVOLVE_PROMPT)?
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
fn reduce(ctx: &Ctx) -> RunResult {
    let count = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i).is_some_and(|d| query::OLYMPOS.matches(&d))
        })
        .count();
    let target = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_REDUCE)?;
    let ops = target
        .into_iter()
        .map(|iid| Op::ModifyDp {
            iid,
            delta: -4000 * (count.min(i32::MAX as usize / 4000) as i32),
            duration: Duration::ThisTurn,
        })
        .collect::<Vec<_>>();
    if ops.is_empty() {
        return delete(ctx);
    };
    Ok(Outcome::then_sequence(ops, |ctx, _| delete(ctx)))
}
fn delete(ctx: &Ctx) -> RunResult {
    let targets = ctx.pick_digimons_sum_capped_prompt(
        Filter::opponent_digimon(),
        CardNumber::new(7000_i32).plus(ctx.dp_deletion_cap_bonus()),
        &DELETE,
    )?;
    Ok(ops_or_nothing(Simultaneous::Delete { targets }.into_ops()))
}
fn attack(ctx: &Ctx) -> RunResult {
    let Some(attacker) = ctx
        .pick_from_iids_prompt(ctx.all_digimons(Filter::your_digimon()), 0, 1, &ATTACK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::OptionalDigimonAttack {
        attacker,
        scope: OptionalAttackScope::Any,
        end_of_turn: true,
    }]))
}
fn dna(ctx: &Ctx) -> RunResult {
    let targets = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| query::GRACE.matches(&d) && !d.dna().is_empty())
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    let Some((hand_idx, sources)) = ctx.pick_dna_field_set_prompt(
        DnaTargetSlot {
            zone: CardZone::Hand,
            candidates: targets,
        },
        DnaSourceSlots::pool(ctx.all_digimons(Filter::your_digimon())),
        None,
        &DNA,
    )?
    else {
        return attack(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::DnaDigivolve {
            hand_idx,
            sources,
            then: None,
        }],
        |ctx, _| attack(ctx),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "P-191",
    name: "アポロモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Red],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(7),
    form: Form::Mega,
    attribute: Attribute::Vaccine,
    traits: &[
        TypeTrait::SHAMAN,
        TypeTrait::OLYMPOS_XII,
        TypeTrait::LIGHT_FANG,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            traits: &["ライトファング"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            traits: &["ナイトクロウ"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[Property::BlastDigivolve, Property::Overflow(4)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "counter",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "{手札}【カウンター】",
                "｛手牌｝【反擊】",
                "{手牌}【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast Digivolve＞",
                "{手札}【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "｛手牌｝【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "{手牌}【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] To 1 of your opponent’s Digimon, give -4000 DP for the turn for each of your Digimon with the [Olympos XII] trait. Then, delete up to 7000 DP total worth of their Digimon.",
                "【登場時】【進化時】ターン終了まで、相手のデジモン1体を特徴に「オリンポス十二神」を持つ自分のデジモン1体ごとに、DP-4000。その後、DP合計7000まで、相手のデジモンを消滅させる。",
                "【登場時】【進化時】在回合結束前，我方每有1隻擁有「奧林匹斯十二神族」特徵的數碼寶貝，對方1隻數碼寶貝的DP值-4000。之後，消滅對方合計在DP值7000以內的數碼寶貝。",
                "【登场时】【进化时】直到回合结束为止，我方场上每存在1只拥有“奥林匹斯十二神族”特征的数码宝贝，对方1只数码宝贝的DP-4000。此后，消灭对方DP合计最高为7000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] 2 of your Digimon may DNA digivolve into [GraceNovamon] in the hand. Then, 1 of your Digimon may attack.",
                "【自分のターン終了時】自分のデジモン2体で手札の「グレイスノヴァモン」にジョグレス進化できる。その後、自分のデジモン1体でアタックできる。",
                "【我方回合結束時】可將我方2隻數碼寶貝合體進化成手牌中的「優雅新星獸」。之後，可以使用我方1隻數碼寶貝進行攻擊。",
                "【我方的回合结束时】可以将我方2只数码宝贝合步进化成手牌中的“优雅新星兽”。此后，可以用我方的1只数码宝贝进行攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] 1 of your Digimon may attack.",
                "【自分のターン終了時】[ターンに1回]自分のデジモン1体でアタックできる。",
                "【我方回合結束時】［每回合1次］可以使用我方1隻數碼寶貝進行攻擊。",
                "【我方的回合结束时】[每回合1次]可以用我方的1只数码宝贝进行攻击。",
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
            When::OnPlayOrDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reduce(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| dna(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| attack(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static SOURCE: CardDef = CardDef {
        number: "T537-EARLY-SOURCE",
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
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        traits: &[
            TypeTrait::TS,
            TypeTrait::ROYAL_BASE,
            TypeTrait::SOC,
            TypeTrait::OLYMPOS_XII,
            TypeTrait::APPMON,
        ],
        ..CardDef::EMPTY
    };
    static TARGET: CardDef = CardDef {
        number: "T537-EARLY-TARGET",
        name: "Target",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SECOND: CardDef = CardDef {
        number: "T537-EARLY-SECOND",
        name: "Second",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T537-EARLY-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        traits: &[TypeTrait::LIBERATOR],
        ..CardDef::EMPTY
    };
    static MATCH: CardDef = CardDef {
        number: "T537-EARLY-MATCH",
        name: "Match",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Yellow, Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[
            TypeTrait::TS,
            TypeTrait::LIBERATOR,
            TypeTrait::ROYAL_BASE,
            TypeTrait::WICKED_GOD,
        ],
        digivolve: &[DigivolveReq {
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static EVOLUTION: CardDef = CardDef {
        number: "T537-EARLY-EVOLUTION",
        name: "ティラノモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        traits: &[TypeTrait::TS, TypeTrait::ROYAL_BASE, TypeTrait::DINOSAUR],
        digivolve: &[DigivolveReq {
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static DRIVER: CardDef = CardDef {
        number: "T537-EARLY-DRIVER",
        name: "Driver",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    fn setup() -> (Game, Registry) {
        let mut cards = crate::cards::all_cards();
        cards.extend([
            &SOURCE, &TARGET, &SECOND, &TAMER, &MATCH, &EVOLUTION, &DRIVER,
        ]);
        let registry = Registry::new(cards);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 3;
        game.memory = 10;
        game.next_iid = 100;
        game.manual_breeding_skip = true;
        game.players[0].hand = vec![CARD.number.into()];
        game.players[0].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
        game.players[1].battle = vec![Instance::new(10, vec![TARGET.number.into()])];
        for p in &mut game.players {
            p.deck = vec![TARGET.number.into(); 12];
            p.security = vec![SecCard::down(TARGET.number.into()); 3];
        }
        (game, registry)
    }
    fn choose(kind: &DecisionKind, decline: bool) -> Answer {
        match kind {
            DecisionKind::Optional { selection } => {
                if decline {
                    Answer::Optional(None)
                } else {
                    Answer::Optional(Some(Box::new(choose(selection, false))))
                }
            }
            DecisionKind::ChoosePendingEffect { options } => {
                Answer::Number(if decline { options.len() as i32 } else { 0 })
            }
            DecisionKind::ChooseReaction { options } => {
                Answer::Number(if decline { options.len() as i32 } else { 0 })
            }
            DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
            DecisionKind::ChooseDigimonSumCapped {
                options,
                values,
                dp_cap,
                ..
            } => {
                let mut total = 0_i32;
                let chosen = options
                    .iter()
                    .zip(values)
                    .filter_map(|(iid, value)| {
                        let next = total.saturating_add(*value);
                        if next > *dp_cap {
                            return None;
                        }
                        total = next;
                        Some(*iid)
                    })
                    .collect();
                Answer::Iids(chosen)
            }
            DecisionKind::ChooseMode {
                labels,
                decline: no,
                ..
            } => {
                let picked = if decline {
                    no.unwrap_or(0)
                } else {
                    labels
                        .iter()
                        .enumerate()
                        .find(|(index, _)| Some(*index) != *no)
                        .map_or(0, |(index, _)| index)
                };
                Answer::Number(picked as i32)
            }
            DecisionKind::YesNo => Answer::Bool(!decline),
            DecisionKind::Confirm => Answer::Bool(true),
            DecisionKind::ChooseDigimon {
                options,
                min,
                allow_none,
                ..
            } if decline && (*min == 0 || *allow_none) => Answer::Iids(vec![]),
            DecisionKind::ChooseCards {
                min, allow_none, ..
            } if decline && (*min == 0 || *allow_none) => Answer::Indices(vec![]),
            DecisionKind::ChooseRevealedRoles { roles, .. } => {
                let mut used = std::collections::BTreeSet::new();
                Answer::RoleIndices(
                    roles
                        .iter()
                        .map(|r| {
                            r.groups
                                .iter()
                                .flat_map(|g| {
                                    let chosen = g
                                        .eligible
                                        .iter()
                                        .filter(|i| !used.contains(*i))
                                        .take(usize::from(g.min))
                                        .copied()
                                        .collect::<Vec<_>>();
                                    used.extend(chosen.iter().copied());
                                    chosen
                                })
                                .collect()
                        })
                        .collect(),
                )
            }
            other => crate::card_test_choices::first_complete_selection(other),
        }
    }
    fn finish<'r>(engine: &mut Engine<'r>, registry: &'r Registry, decline: bool) {
        for _ in 0..64 {
            let Some(d) = engine.decision().cloned() else {
                return;
            };
            let a = choose(&d.kind, decline);
            assert!(!matches!(
                answer(engine, registry, a),
                StepResult::Failed(_)
            ));
        }
        panic!("real public choices did not complete")
    }
    fn act<'r>(engine: &mut Engine<'r>, registry: &'r Registry, action: Action, decline: bool) {
        assert!(!matches!(
            input(engine, registry, Ok(action)),
            StepResult::Failed(_)
        ));
        finish(engine, registry, decline);
    }
    #[test]
    fn olympus_count_changes_dp_before_sum_deletion() {
        let (mut g, r) = setup();
        g.players[1]
            .battle
            .push(Instance::new(11, vec![SECOND.number.into()]));
        let mut e = Engine::new(g, &r);
        act(
            &mut e,
            &r,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            true,
        );
        assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 10));
        assert!(e.game().players[1].battle.iter().any(|i| i.iid == 11));
        assert!(CARD.properties.contains(&Property::Overflow(4)));
    }
    #[test]
    fn inherited_end_turn_may_attack_and_decline_keeps_security() {
        for decline in [true, false] {
            let (mut g, r) = setup();
            g.players[0].hand.clear();
            g.players[0].battle[0] =
                Instance::new(1, vec![CARD.number.into(), SOURCE.number.into()]);
            let mut e = Engine::new(g, &r);
            act(&mut e, &r, Action::Pass, decline);
            assert_eq!(
                e.game().players[1].security.len(),
                if decline { 3 } else { 2 }
            );
        }
    }
    #[test]
    fn real_blast_counter_digivolves_for_free() {
        let (mut g, r) = setup();
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle[0].suspended = true;
        let mut e = Engine::new(g, &r);
        act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Digimon(1),
            },
            false,
        );
        assert_eq!(
            e.game().players[0].battle[0]
                .stack_top()
                .map(String::as_str),
            Some(CARD.number)
        );
        assert_eq!(e.game().memory, -10);
    }
    #[test]
    fn real_ace_departure_pays_overflow() {
        let (mut g, r) = setup();
        g.players[0].hand.clear();
        g.players[0].battle = vec![
            Instance::new(1, vec![CARD.number.into()]),
            Instance::new(2, vec![DRIVER.number.into()]),
        ];
        let mut e = Engine::new(g, &r);
        act(&mut e, &r, Action::ActivateMain { iid: 2 }, false);
        assert_eq!(e.game().memory, 6);
        assert!(e.game().players[0].trash.iter().any(|c| c == CARD.number));
    }
    #[test]
    fn end_turn_named_dna_uses_real_pair_then_can_decline_attack() {
        static BLUE6: CardDef = CardDef {
            number: "T537-BLUE6",
            name: "Blue6",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        static GRACE: CardDef = CardDef {
            number: "T537-GRACE",
            name: "グレイスノヴァモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red, Color::Blue],
            level: CardNumber::new(7),
            dp: CardNumber::new(15000),
            play_cost: CardNumber::new(15),
            dna: &[DnaReq {
                left: DnaSourceSpec {
                    color: Some(Color::Red),
                    level: Some(6),
                },
                right: DnaSourceSpec {
                    color: Some(Color::Blue),
                    level: Some(6),
                },
                cost: 0,
            }],
            ..CardDef::EMPTY
        };
        for seat in [0, 1] {
            for decline_attack in [true, false] {
                let (mut game, _) = setup();
                let mut cards = crate::cards::all_cards();
                cards.extend([&SOURCE, &TARGET, &BLUE6, &GRACE]);
                let registry = Registry::new(cards);
                game.players[0].battle = vec![
                    Instance::new(1, vec![CARD.number.into()]),
                    Instance::new(2, vec![BLUE6.number.into()]),
                ];
                game.players[0].hand = vec![GRACE.number.into()];
                if seat == 1 {
                    game.players.swap(0, 1);
                    game.turn = 1;
                    game.memory = -10;
                }
                let mut engine = Engine::new(game, &registry);
                assert!(!matches!(
                    input(&mut engine, &registry, Ok(Action::Pass)),
                    StepResult::Failed(_)
                ));
                let decision = engine.decision().unwrap();
                let DecisionKind::ChooseGrouped {
                    options, groups, ..
                } = decision.kind.selection_kind()
                else {
                    panic!("actual named DNA selection")
                };
                let a =
                    dna_grouped_answer(options, groups, GRACE.number, &[CARD.number, BLUE6.number]);
                assert!(!matches!(
                    answer(&mut engine, &registry, a),
                    StepResult::Failed(_)
                ));
                finish(&mut engine, &registry, decline_attack);
                assert_eq!(engine.game().players[seat].battle.len(), 1);
                assert_eq!(
                    engine.game().players[seat].battle[0]
                        .stack_top()
                        .map(String::as_str),
                    Some(GRACE.number)
                );
                assert_eq!(
                    engine.game().players[1 - seat].security.len(),
                    if decline_attack { 3 } else { 2 }
                );
                assert_eq!(
                    engine.game().players[seat].battle[0].suspended,
                    !decline_attack
                );
            }
        }
    }
    #[test]
    fn special_light_fang_and_night_claw_routes_require_level_at_both_seats() {
        const ROUTE_SOURCE: CardDef = CardDef {
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(5),
            dp: CardNumber::new(1000),
            ..CardDef::EMPTY
        };
        static CASES: &[CardDef] = &[
            CardDef {
                number: "T537-P191-ROUTE-light",
                name: "Route",
                traits: &[TypeTrait::LIGHT_FANG],
                ..ROUTE_SOURCE
            },
            CardDef {
                number: "T537-P191-ROUTE-night",
                name: "Route",
                traits: &[TypeTrait::NIGHT_CLAW],
                ..ROUTE_SOURCE
            },
            CardDef {
                number: "T537-P191-ROUTE-unrelated",
                name: "Route",
                traits: &[],
                ..ROUTE_SOURCE
            },
            CardDef {
                number: "T537-P191-ROUTE-wrong-level",
                name: "Route",
                traits: &[TypeTrait::LIGHT_FANG, TypeTrait::NIGHT_CLAW],
                level: CardNumber::new(4),
                ..ROUTE_SOURCE
            },
        ];
        for seat in [0, 1] {
            for (source, qualifies) in CASES.iter().zip([true, true, false, false]) {
                let (mut game, _) = setup();
                let mut cards = crate::cards::all_cards();
                cards.push(&TARGET);
                cards.extend(CASES.iter());
                let registry = Registry::new(cards);
                game.players[0].battle = vec![Instance::new(1, vec![source.number.into()])];
                game.players[1].battle.clear();
                if seat == 1 {
                    game.players.swap(0, 1);
                    game.turn = 1;
                    game.memory = -10;
                }
                let action = Action::Digivolve {
                    player: seat,
                    hand_idx: 0,
                    target: 1,
                };
                assert_eq!(
                    crate::legal_actions(&game, &registry)
                        .unwrap()
                        .contains(&action),
                    qualifies,
                    "{} at seat {seat}",
                    source.number
                );
                if qualifies {
                    let mut engine = Engine::new(game, &registry);
                    act(&mut engine, &registry, action, true);
                    assert_eq!(
                        engine.game().memory,
                        if seat == 0 { 10 - 3 } else { -10 + 3 }
                    );
                    assert_eq!(
                        engine.game().players[seat].battle[0]
                            .stack_top()
                            .map(String::as_str),
                        Some(CARD.number)
                    );
                }
            }
        }
    }
    #[test]
    fn varied_olympus_count_sets_live_dp_and_exact_sum_boundary_at_both_seats() {
        const SMALL: CardDef = CardDef {
            name: "Small",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static TWO: CardDef = CardDef {
            number: "T537-P191-TWO",
            dp: CardNumber::new(2000),
            ..SMALL
        };
        static THREE: CardDef = CardDef {
            number: "T537-P191-THREE",
            dp: CardNumber::new(3000),
            ..SMALL
        };
        for seat in [0, 1] {
            for count in [1, 2] {
                let (mut game, _) = setup();
                let mut cards = crate::cards::all_cards();
                cards.extend([&SOURCE, &TARGET, &SECOND, &TWO, &THREE]);
                let registry = Registry::new(cards);
                if count == 2 {
                    game.players[0]
                        .battle
                        .push(Instance::new(2, vec![SOURCE.number.into()]));
                }
                game.players[1].battle = vec![
                    Instance::new(10, vec![SECOND.number.into()]),
                    Instance::new(11, vec![TWO.number.into()]),
                    Instance::new(12, vec![THREE.number.into()]),
                ];
                if seat == 1 {
                    game.players.swap(0, 1);
                    game.turn = 1;
                    game.memory = -10;
                }
                let mut engine = Engine::new(game, &registry);
                assert!(!matches!(
                    input(
                        &mut engine,
                        &registry,
                        Ok(Action::Digivolve {
                            player: seat,
                            hand_idx: 0,
                            target: 1,
                        })
                    ),
                    StepResult::Failed(_)
                ));
                assert!(!matches!(
                    answer(&mut engine, &registry, Answer::Iids(vec![10])),
                    StepResult::Failed(_)
                ));
                let decision = engine.decision().unwrap();
                let DecisionKind::ChooseDigimonSumCapped {
                    options,
                    values,
                    dp_cap,
                    ..
                } = decision.kind.selection_kind()
                else {
                    panic!("actual post-reduction sum choice")
                };
                assert_eq!(
                    crate::effective_dp(engine.game(), &registry, 10),
                    13000 - 4000 * count
                );
                assert_eq!(*dp_cap, 7000);
                assert_eq!(
                    values[options.iter().position(|iid| *iid == 10).unwrap()],
                    13000 - 4000 * count
                );
                if count == 2 {
                    assert_eq!(
                        crate::effective_dp(engine.game(), &registry, 10)
                            + crate::effective_dp(engine.game(), &registry, 11),
                        *dp_cap
                    );
                    assert!(
                        crate::effective_dp(engine.game(), &registry, 10)
                            + crate::effective_dp(engine.game(), &registry, 12)
                            > *dp_cap
                    );
                }
                let selected = if count == 2 {
                    vec![10, 11]
                } else {
                    vec![11, 12]
                };
                assert!(!matches!(
                    answer(&mut engine, &registry, Answer::Iids(selected)),
                    StepResult::Failed(_)
                ));
                finish(&mut engine, &registry, true);
                assert_eq!(
                    engine.game().players[1 - seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 10),
                    count == 1
                );
                assert!(
                    !engine.game().players[1 - seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 11)
                );
                assert_eq!(
                    engine.game().players[1 - seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 12),
                    count == 2
                );
            }
        }
    }
    #[test]
    fn actual_field_to_under_movement_pays_no_overflow_at_both_seats() {
        static MOVE: CardDef = CardDef {
            number: "T537-P191-MOVE",
            name: "Move",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(3),
            dp: CardNumber::new(1000),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(Outcome::Sequence(vec![Op::PlaceUnderAsDigivolution {
                            source: ctx.game.test_reference(1),
                            host: ctx.game.test_reference(3),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        for seat in [0, 1] {
            let (mut game, _) = setup();
            let mut cards = crate::cards::all_cards();
            cards.extend([&TARGET, &MOVE]);
            let registry = Registry::new(cards);
            game.players[0].hand.clear();
            game.players[0].battle = vec![
                Instance::new(1, vec![CARD.number.into()]),
                Instance::new(2, vec![MOVE.number.into()]),
                Instance::new(3, vec![TARGET.number.into()]),
            ];
            if seat == 1 {
                game.players.swap(0, 1);
                game.turn = 1;
                game.memory = -10;
            }
            let mut engine = Engine::new(game, &registry);
            act(
                &mut engine,
                &registry,
                Action::ActivateMain { iid: 2 },
                false,
            );
            assert_eq!(engine.game().memory, if seat == 0 { 10 } else { -10 });
            assert!(
                !engine.game().players[seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 1)
            );
            let host = engine.game().players[seat]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .unwrap();
            assert_eq!(
                host.stack(),
                vec![CARD.number.to_string(), TARGET.number.to_string()]
            );
            assert!(
                !engine.game().players[seat]
                    .trash
                    .iter()
                    .any(|c| c == CARD.number)
            );
        }
    }
}
