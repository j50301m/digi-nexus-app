//! BT21-094 Armor Digivolution（アーマー進化） — Option / Blue / play cost 3.
//! [Effect]
//!   [Main] Reveal the top 3 cards of your deck. Add 1 card with [Davis Motomiya] in its name and
//!     1 card with the [Free] trait among them to the hand. Trash the rest. Then, place this card in
//!     the battle area.
//!   [All Turns] When the top stacked card of any your [Armor Form] trait Digimon is trashed,
//!     ＜Delay＞.
//!     ・1 of your Digimon may digivolve into a Digimon card with the [Armor Form] trait in the hand
//!       without paying the cost.
//! [Inherited] (none — Options have no inherited box)
//! [Security] [Security] Activate this card's [Main] effects.
//! (no official Q&A)
//!
//! References: Q1740, §15-7-5, §16-17.

use crate::card_query::catalog::bt21_094 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt21_094::GROUP_DAVIS_NAMED;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt21_094::GROUP_FREE_ATTRIBUTE;

use crate::decision::prompt::catalog::bt21_094::DELAY_GATE;
use crate::decision::prompt::catalog::bt21_094::DELAY_SOURCE;
use crate::decision::prompt::catalog::bt21_094::DELAY_TARGET;
use crate::decision::prompt::catalog::bt21_094::REVEAL_DAVIS;
use crate::decision::prompt::catalog::bt21_094::REVEAL_FREE;

/// "1 card with [Davis Motomiya] in its name" — any card type, name-contains (§A7 alias-aware).
fn davis_named(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_CONTAINS_1)
}
/// "1 card with the [Free] trait" — the [Free] ATTRIBUTE (never a trait).
fn free_attribute(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt21_094::TRAIT_EXACT_1.matches(&d)
}
/// "a Digimon card with the [Armor Form] trait" — the digivolve target (in the hand).
fn armor_form_digimon(d: &impl CardTraits) -> bool {
    d.is_digimon_card() && crate::card_query::catalog::bt21_094::TRAIT_EXACT_2.matches(&d)
}

/// The hand slots `source` may digivolve into — the engine's own enumeration on the axes the op
/// below declares, narrowed by the face's own [Armor Form].
fn armor_slots_for(ctx: &Ctx, source: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &source,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt21_094::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| armor_form_digimon(&d),
    )
}

/// The hand [Armor Form] Digimon cards (with their hand index) at least one of your field Digimon
/// can digivolve into.
fn armor_hand_slots(ctx: &Ctx) -> Vec<(usize, CardId)> {
    let mut slots: Vec<usize> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .flat_map(|s| armor_slots_for(ctx, s))
        .collect();
    slots.sort_unstable();
    slots.dedup();
    slots
        .into_iter()
        .filter_map(|i| ctx.game.own_hand().get(i).map(|c| (i, c.clone())))
        .collect()
}

/// effect[0] `[Main]` / effect[2] `[Security]`: reveal top 3, add a [Davis Motomiya]-name card AND a
/// [Free]-attribute card (two distinct offsets), trash the rest, then place this Option in battle.
fn reveal_add_place(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::Trash,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // Revealed in display order (offset 0 = top of deck = `Vec` tail).
            let offsets_where = |pred: fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            // ONE window: group A a [Davis Motomiya]-name card, group B a [Free]-attribute
            // card — each mandatory when a candidate exists; "two DISTINCT cards" is the window's
            // unconditional cross-role exclusion.
            let davis_offsets = offsets_where(davis_named);
            let free_offsets = offsets_where(free_attribute);
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: REVEAL_DAVIS.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_DAVIS_NAMED.clone()),
                            eligible: davis_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: REVEAL_FREE.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_FREE_ATTRIBUTE.clone()),
                            eligible: free_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            let mut to_hand_offsets: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
            to_hand_offsets.extend(sets.get(1).cloned().unwrap_or_default());
            Ok(Outcome::Sequence(vec![
                Op::RouteRevealed {
                    batch,
                    routes: vec![RevealRoute::Hand(to_hand_offsets)],
                    rest: RevealRemainder::Trash,
                },
                Op::PlaceThisOptionInBattle,
            ]))
        },
    ))
}

/// effect[1] `[All Turns]` ＜Delay＞ (N4): when the top card of one of your [Armor Form] Digimon is
/// trashed, by trashing this Option, digivolve 1 of your Digimon into an [Armor Form] hand card free.
const DELAY_ARMOR_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::TopCardTrashed { owner, card } = &ctx.event else {
            return false;
        };
        // "any YOUR [Armor Form] Digimon" — own-side, and the trashed identity carried [Armor Form].
        if *owner != ctx.controller
            || !ctx
                .registry
                .get(card)
                .is_some_and(|d| armor_form_digimon(&d))
        {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §16-17 ＜Delay＞: can't activate the turn this Option entered the battle area.
        if ctx
            .game
            .instance(&me)
            .is_none_or(|__i| __i.entered_turn() == ctx.game.turn_count())
        {
            return false;
        }
        // §16-17's trash cost is always payable; §15-7-5 leaves the hand [Armor Form] pool (and the
        // sources whose lines accept it) to the continuation.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-8-3-7: the target card and its source are chosen on the board the cost left
            // behind.
            let hand_cands = armor_hand_slots(ctx);
            if hand_cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = hand_cands.iter().map(|(_, c)| c.clone()).collect();
            let Some(&pos) = ctx
                .pick_from_cards_prompt(opts, 1, 1, &DELAY_TARGET)?
                .first()
            else {
                return Ok(Outcome::Nothing);
            };
            let Some((hand_index, _)) = hand_cands.get(pos).cloned() else {
                return Ok(Outcome::Nothing);
            };
            // Only the Digimon the chosen card's own printed lines accept (Q1740).
            let valid_sources: Vec<Iid> = ctx
                .all_digimons(Filter::your_digimon())
                .into_iter()
                .filter(|s| armor_slots_for(ctx, s.clone()).contains(&hand_index))
                .collect();
            let Some(source) = ctx
                .pick_from_iids_prompt(valid_sources, 1, 1, &DELAY_SOURCE)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
                controller: ctx.controller,
                target: source,
                hand_index,
                payment: Payment::WithoutPaying,
                requirements: crate::effect_evolution::catalog::bt21_094::RESPECT.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT21-094",
    name: "アーマー進化",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effects.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮這張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Reveal the top 3 cards of your deck. Add 1 card with [Davis Motomiya] in its name and 1 card with the [Free] trait among them to the hand. Trash the rest. Then, place this card in the battle area.",
                "【メイン】自分のデッキの上から3枚オープンする。その中の名称に「本宮大輔」を含むカード1枚と特徴に「フリー」を持つカード1枚を手札に加える。残りは破棄する。その後、このカードをバトルエリアに置く。",
                "【主要】從我方卡組最上面翻開3張卡片。將其中1張名稱包含「本宮大輔」的卡片和1張擁有「自由種」特徵的卡片加入手牌。廢除其餘卡片。之後，將這張卡片放置在戰鬥區。",
                "【主要】翻开我方卡组最上方的3张卡牌。将其中1张名称中包含“本宫大辅”的卡牌和1张拥有“自由”特征的卡牌加入手牌。剩余的卡牌丢弃。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When the top stacked card of any your [Armor Form] trait Digimon is trashed, ＜Delay＞.・1 of your Digimon may digivolve into a Digimon card with the [Armor Form] trait in the hand without paying the cost.",
                "【お互いのターン】特徴に「アーマー体」を持つ自分のデジモンに重ねられているカードが上から破棄されたとき、≪ディレイ≫。・自分のデジモン1体を手札の特徴に「アーマー体」を持つデジモンカードにコストを支払わずに進化できる。",
                "【雙方回合】從上面被廢除疊放在我方擁有「裝甲體」特徵的數碼寶貝的卡片時，《延遲》。・我方1隻數碼寶貝不需耗費消耗值即可進化成手牌中擁有「裝甲體」特徵的數碼寶貝卡。",
                "【双方的回合】当重叠在我方拥有“装甲体”特征的数码宝贝最上方的卡牌被丢弃时，《延迟》。\n·可以不支付费用将我方1只数码宝贝进化成手牌中拥有“装甲体”特征的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| reveal_add_place(ctx),
        }),
        Effect::staged(
            When::TopCardTrashed,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_ARMOR_DIGIVOLVE_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_add_place(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DAVIS: CardDef = CardDef {
        number: "T-DAVIS",
        name: "本宮大輔",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FREEMON: CardDef = CardDef {
        number: "T-FREE",
        name: "Freemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        attribute: Attribute::Free,
        level: CardNumber::new(2),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Digi-Egg source ("Digimon of Courage") and an [Armor Form] Digimon that digivolves from it.
    static DEGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Digi-Egg of Courage",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static ARMOR: CardDef = CardDef {
        number: "T-ARMOR",
        name: "フレイドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[],
        form: Form::Armor,
        digivolve: &[DigivolveReq {
            level: Some(2),
            cost: 0,
            name: Some("Digi-Egg of Courage"),
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    /// Runs to idle through the ＜Delay＞, recording the card lists and the source lists offered.
    fn run_delay(
        e: &mut Engine<'_>,
        mut r: StepResult,
    ) -> (Vec<Vec<CardId>>, Vec<Vec<crate::Iid>>) {
        let mut cards: Vec<Vec<CardId>> = Vec::new();
        let mut sources: Vec<Vec<crate::Iid>> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    cards.push(options);
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    let first = options.first().copied();
                    sources.push(options);
                    e.answer_choice(Answer::Iids(first.into_iter().collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        (cards, sources)
    }

    // [Main]: reveal 3 → add the Davis + the [Free] card, trash the filler, place the Option in battle.
    #[test]
    fn main_adds_davis_and_free_then_places() {
        let reg = Registry::new(vec![&CARD, &DAVIS, &FREEMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-FILL"])); // a blue field card for §4-22 (Digimon is red — use another)
        g.players[0].battle.push(inst(2, &["T-FREE"])); // a blue [Free] field card satisfies the blue requirement
        g.players[0].hand = vec!["BT21-094".into()];
        // tail = top: revealed top 3 = DAVIS(o0), FREEMON(o1), FILLER(o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-FREE".into(), "T-DAVIS".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            // ONE window: take each role's first eligible in order (Davis at position 0, the
            // [Free] card at position 1).
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-DAVIS".to_string()),
            "Davis added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FREE".to_string()),
            "[Free] card added"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "the rest trashed"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT21-094")),
            "the Option was placed in the battle area"
        );
    }

    // [Security]: the same reveal+add+place body, driven from the security stack.
    #[test]
    fn security_adds_davis_and_free_then_places() {
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK",
            name: "Attackmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(6),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ATTACKER, &DAVIS, &FREEMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-ATK"]));
        g.players[0].security = vec!["BT21-094".into()];
        // tail = top: revealed top 3 = DAVIS(o0), FREEMON(o1), FILLER(o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-FREE".into(), "T-DAVIS".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-DAVIS".to_string()),
            "Davis added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FREE".to_string()),
            "[Free] card added"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT21-094")),
            "the Option was placed in the battle area"
        );
    }

    // [All Turns] ＜Delay＞ (N4): the top card of your [Armor Form] Digimon is trashed → trash this
    // Option + digivolve a field Digimon into an [Armor Form] card in hand for free.
    #[test]
    fn delay_digivolves_into_armor_form_on_top_card_trashed() {
        // A helper whose [Main] trashes the top of the [Armor Form] Digimon at iid 5.
        static TRASHER: CardDef = CardDef {
            number: "T-TRASH",
            name: "Trashmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::TrashTopOfStack {
                                iid: ctx.game.test_reference(5),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TRASHER, &ARMOR, &DEGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        // The placed Option (entered a previous turn — the ＜Delay＞ lock is clear).
        g.players[0]
            .battle
            .push(inst(1, &["BT21-094"]).with_effect_placement());
        // A field Digi-Egg source that the hand [Armor Form] card digivolves from.
        g.players[0].battle.push(inst(3, &["T-EGG"]));
        // The [Armor Form] Digimon whose top gets trashed (de-forms to its under-card).
        g.players[0].battle.push(inst(5, &["T-FILL", "T-ARMOR"]));
        // The Main-phase trasher.
        g.players[0].battle.push(inst(7, &["T-TRASH"]));
        g.players[0].hand = vec!["T-ARMOR".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-1-3 draw source
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 7 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![3])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 3)
            .expect("the Digi-Egg source");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-ARMOR"),
            "the field Digimon digivolved into the [Armor Form] card"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the ＜Delay＞ trashed the Option"
        );
    }

    // Q1740: the free digivolution still needs a line that accepts the source — a Lv.3
    // non-Digi-Egg source never meets the [Armor Form] card's "Lv.2 [Digi-Egg of Courage]" line,
    // so that card is not offered at all and only the §16-17 trash cost happens.
    #[test]
    fn a_card_no_source_line_accepts_is_not_offered() {
        static TRASHER: CardDef = CardDef {
            number: "T-TRASH",
            name: "Trashmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::TrashTopOfStack {
                                iid: ctx.game.test_reference(5),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TRASHER, &ARMOR, &DEGG, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT21-094"]).with_effect_placement());
        g.players[0].battle.push(inst(5, &["T-FILL", "T-ARMOR"]));
        g.players[0].battle.push(inst(7, &["T-TRASH"]));
        g.players[0].hand = vec!["T-ARMOR".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::ActivateMain { iid: 7 });
        let (cards, _) = run_delay(&mut e, r);
        assert!(
            cards.is_empty(),
            "no source line accepts it → nothing offered"
        );
        let c = e.committed();
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 7)
            .expect("the would-be source");
        assert_eq!(src.stack(), ["T-TRASH"], "the stack is untouched");
        assert_eq!(c.players[0].hand, ["T-ARMOR"], "the card stayed in hand");
        assert_eq!(c.memory, 10);
    }

    // With a Digi-Egg on the field the same card IS offered — and the source pick lists only the
    // Digimon its printed line accepts, not the Lv.3s beside it.
    #[test]
    fn only_the_sources_the_chosen_line_accepts_are_offered() {
        static TRASHER: CardDef = CardDef {
            number: "T-TRASH",
            name: "Trashmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::TrashTopOfStack {
                                iid: ctx.game.test_reference(5),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TRASHER, &ARMOR, &DEGG, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT21-094"]).with_effect_placement());
        g.players[0].battle.push(inst(5, &["T-FILL", "T-ARMOR"]));
        g.players[0].battle.push(inst(7, &["T-TRASH"]));
        g.players[0].battle.push(inst(8, &["T-EGG"])); // the only legal source
        g.players[0].hand = vec!["T-ARMOR".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::ActivateMain { iid: 7 });
        let (cards, sources) = run_delay(&mut e, r);
        assert_eq!(
            cards,
            vec![vec!["T-ARMOR".to_string()]],
            "the hand [Armor Form] card is offered"
        );
        assert_eq!(
            sources,
            vec![vec![8]],
            "only the Digi-Egg is a legal source"
        );
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 8)
            .expect("the Digi-Egg source");
        assert_eq!(host.stack_top().map(String::as_str), Some("T-ARMOR"));
    }

    // §15-7-5: with no hand [Armor Form] card to digivolve into, the ＜Delay＞ gate is still offered
    // and saying yes really trashes the Option (the §16-17 cost).
    #[test]
    fn the_delay_gate_is_offered_with_no_armor_form_in_hand() {
        static TRASHER: CardDef = CardDef {
            number: "T-TRASH",
            name: "Trashmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::TrashTopOfStack {
                                iid: ctx.game.test_reference(5),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TRASHER, &ARMOR, &DEGG, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT21-094"]).with_effect_placement());
        g.players[0].battle.push(inst(3, &["T-EGG"]));
        g.players[0].battle.push(inst(5, &["T-FILL", "T-ARMOR"]));
        g.players[0].battle.push(inst(7, &["T-TRASH"]));
        g.players[0].hand = vec![]; // no [Armor Form] card to digivolve into
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 7 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&DELAY_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DELAY_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            saw_gate,
            "the ＜Delay＞ gate was offered with an empty benefit"
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the ＜Delay＞ cost was really paid (the Option was trashed)"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-EGG"),
            "nothing digivolved"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // ＜Delay＞ same-turn lock: an Option placed THIS turn can't activate its ＜Delay＞.
    #[test]
    fn delay_locked_the_turn_it_entered() {
        static TRASHER: CardDef = CardDef {
            number: "T-TRASH",
            name: "Trashmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::TrashTopOfStack {
                                iid: ctx.game.test_reference(5),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TRASHER, &ARMOR, &DEGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        let mut opt = inst(1, &["BT21-094"]).with_effect_placement();
        opt.entered_turn = 4; // entered THIS turn → locked
        g.players[0].battle.push(opt);
        g.players[0].battle.push(inst(3, &["T-EGG"]));
        g.players[0].battle.push(inst(5, &["T-FILL", "T-ARMOR"]));
        g.players[0].battle.push(inst(7, &["T-TRASH"]));
        g.players[0].hand = vec!["T-ARMOR".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::ActivateMain { iid: 7 });
        assert_eq!(
            r,
            StepResult::Idle,
            "no ＜Delay＞ offer the turn the Option entered"
        );
        assert!(
            e.committed().players[0].battle.iter().any(|i| i.iid == 1),
            "the Option survives"
        );
    }
}
