//! EX5-019 Antylamon（アンティラモン） — Digimon / Blue / Lv.5 / DP 7000 / play 7 / Ultimate / Data /
//!   [Holy Beast]/[Deva].
//! Digivolve: (none printed — played, or via effects.)
//! [Effect]
//!   [On Play] ＜Draw 1＞. Then, you may play 1 [Deva] trait Digimon card without the same name as
//!     the cards in your battle area or trash from your hand to an empty space in your breeding area
//!     without paying the cost.
//!   [When Attacking] Trash the bottom digivolution card of 1 of your opponent's Digimon.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] If this Digimon has the [Four Sovereigns] or [God Beast] trait,
//!     gain 1 memory.
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_019::TRASH_BOTTOM_PICK;

/// `[When Attacking]`: trash the bottom digivolution card of 1 of the opponent's Digimon
/// (mandatory when a target exists). Any of the opponent's Digimon may be chosen, one without digivolution cards included (Q2007); the trash then simply does nothing.
fn on_attacking_trash_bottom(ctx: &Ctx) -> RunResult {
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &TRASH_BOTTOM_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::TrashBottomDigivolution {
        iid: target,
        count: Declared::Fixed(1),
    }]))
}

/// Inherited `[When Attacking][OPT]`: while buried, when the carrier attacks and its top has
/// [Four Sovereigns] or [God Beast], gain 1 memory.
fn inherited_on_attacking_gain_memory(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if top_card_def(ctx.game, ctx.registry, me).is_none_or(|d| {
        !(crate::card_query::catalog::ex5_019::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex5_019::TRAIT_EXACT_2.matches(&d))
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX5-019",
    name: "アンティラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    traits: &[crate::TypeTrait::HOLY_BEAST, crate::TypeTrait::DEVA],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] Trash the bottom digivolution card of 1 of your opponent's Digimon.",
                "【アタック時】相手のデジモン1体の進化元を、下から1枚破棄する。",
                "【攻擊時】從最下面廢除對方1隻數碼寶貝的進化元卡1張。",
                "【攻击时】丢弃对方1只数码宝贝最下方的1张进化源。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] ＜Draw 1＞. Then, you may play 1 [Deva] trait Digimon card without the same name as the cards in your battle area or trash from your hand to an empty space in your breeding area without paying the cost.",
                "【登場時】≪1ドロー≫。その後、自分の手札から、自分のバトルエリアとトラッシュに同じ名称のカードがない、特徴に「デーヴァ」を持つデジモンカード1枚を、空いている自分の育成エリアにコストを支払わずに登場できる。",
                "【登場時】《1抽》。之後，從我方手牌中，1張在我方戰鬥區和廢卡區中沒有相同名稱、擁有「十二神將」特徵的數碼寶貝卡不需耗費消耗值即可在我方育成區空位登場。",
                "【登场时】《抽1张卡》。此后，可以从我方的手牌中，不支付费用将1张与我方战斗区和废弃区中的卡牌不同名称，且拥有“十二神将”特征的数码宝贝卡牌登场到我方空闲的养成区中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】［ターンに1回］",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] If this Digimon has the [Four Sovereigns] or [God Beast] trait, gain 1 memory.",
                "【アタック時】［ターンに1回］このデジモンが特徴に「四聖獣」/「神獣型」を持つなら、メモリー+1。",
                "【攻擊時】［每回合1次］若此數碼寶貝擁有「四聖獸」/「神獸型」特徵，記憶體+1。",
                "【攻击时】[每回合1次]若此数码宝贝拥有“四圣兽”/“神兽型”特征，则内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    deva_draw_then_breed(ctx, &crate::card_query::catalog::ex5_019::TRAIT_EXACT_3)
                },
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_attacking_trash_bottom(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_on_attacking_gain_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An opponent Digimon carrying a digivolution card.
    static FOE_TOP: CardDef = CardDef {
        number: "T-FTOP",
        name: "FoeTop",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE_UNDER: CardDef = CardDef {
        number: "T-FUND",
        name: "FoeUnder",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Four Sovereigns] Lv.6 host over the buried Antylamon (fires the inherited gain-memory).
    static FOUR_SOV: CardDef = CardDef {
        number: "T-4SOV",
        name: "Sovereignmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::FOUR_SOVEREIGNS],
        ..CardDef::EMPTY
    };
    static PLAIN_TOP: CardDef = CardDef {
        number: "T-PTOP",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn drain(e: &mut Engine, mut r: StepResult, opp: crate::Iid) -> StepResult {
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![opp])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        r
    }

    // A [Deva] Digimon in hand — the NEW-2 breed candidate.
    static DEVA: CardDef = CardDef {
        number: "T-DEVA",
        name: "Devamon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::HOLY_BEAST, crate::TypeTrait::DEVA],
        ..CardDef::EMPTY
    };

    // [On Play] (effect index 0): ＜Draw 1＞, then breed the eligible [Deva] into the empty
    // breeding area for free.
    #[test]
    fn on_play_draws_then_breeds_a_deva() {
        let reg = Registry::new(vec![&CARD, &DEVA, &FOE_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX5-019".into(), "T-DEVA".into()];
        g.players[0].deck = vec!["T-FUND".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Bool(true),       // the "you may … breed" gate
                Answer::Indices(vec![0]), // the lone eligible [Deva]
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .breeding
                .iter()
                .any(|i| i.stack_top().is_some_and(|s| s == "T-DEVA")),
            "the [Deva] was played to the empty breeding area"
        );
        assert_eq!(c.players[0].deck.len(), 2, "＜Draw 1＞ came off the deck");
        assert_eq!(c.memory, 10 - 7, "only the printed play cost was paid");
    }

    // [When Attacking]: Antylamon (top, attacking) trashes the bottom digivolution card of the
    // opponent Digimon (its under-card lands in the opponent's trash; the top form is kept).
    #[test]
    fn on_attacking_trashes_bottom_digivolution() {
        let reg = Registry::new(vec![&CARD, &FOE_TOP, &FOE_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-019"])); // Antylamon attacks
        g.players[1].battle.push(inst(10, &["T-FUND", "T-FTOP"])); // 1 digivolution card (T-FUND)
        g.players[1].security = vec![SecCard::down("T-FUND".into())];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let r = drain(&mut e, r, 10);
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("foe");
        assert_eq!(
            foe.stack(),
            vec!["T-FTOP".to_string()],
            "bottom digivolution card trashed, form kept"
        );
        assert!(
            c.players[1]
                .trash
                .iter()
                .any(|card| card.number() == &"T-FUND".to_string()),
            "the trashed under-card is in trash"
        );
    }

    // A bare opponent Digimon (no digivolution card) is NOT a target → the [When Attacking] no-ops.
    #[test]
    fn no_target_when_opponent_has_no_digivolution_cards() {
        let reg = Registry::new(vec![&CARD, &FOE_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-019"]));
        g.players[1].battle.push(inst(10, &["T-FTOP"])); // no digivolution card
        g.players[1].security = vec![SecCard::down("T-FTOP".into())];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let r = drain(&mut e, r, 10);
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("foe");
        assert_eq!(
            foe.stack(),
            vec!["T-FTOP".to_string()],
            "bare Digimon untouched"
        );
    }

    // Inherited [When Attacking][OPT]: buried under a [Four Sovereigns] host that attacks → +1 memory;
    // revert-proof — a non-trait host grants nothing.
    #[test]
    fn inherited_gains_memory_under_four_sovereigns() {
        let reg = Registry::new(vec![&CARD, &FOUR_SOV, &PLAIN_TOP, &FOE_UNDER]);
        for (top, expect_gain) in [("T-4SOV", true), ("T-PTOP", false)] {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 6;
            g.memory = 3;
            g.next_iid = 40;
            g.players[0].battle.push(inst(1, &["EX5-019", top])); // Antylamon buried under host
            g.players[1].security = vec![SecCard::down("T-FUND".into())]; // weak security → attacker survives
            let before = crate::memory_from(&g, 0);
            let mut e = Engine::new(g, &reg);
            let r = e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            });
            let r = drain(&mut e, r, 1);
            assert_eq!(r, StepResult::Idle);
            let got = crate::memory_from(e.committed(), 0);
            if expect_gain {
                assert_eq!(
                    got,
                    before + 1,
                    "[Four Sovereigns] host attacking → +1 memory"
                );
            } else {
                assert_eq!(got, before, "non-trait host → no memory");
            }
        }
    }
}
