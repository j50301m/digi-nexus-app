//! BT24-056 Dezipmon（デジップモン） — Digimon / Black / Lv.4 / DP 5000 / play 5 / Sup./Appmon / System /
//!   [Zip]/[Unzip].
//! Digivolve: 黒 Lv.3から2; 全 並から2 (rainbow circle; no color restriction).
//! [Effect]
//!   ＜Blocker＞
//!   [On Play] [When Digivolving] Until your opponent's turn ends, their effects can't return 1 of
//!     your Digimon with the [System], [Life] or [Transmutation] trait to hands or decks.
//! [Link DP] DP+3000
//! [Link Condition] ＜Link＞ [Appmon] trait: Cost 2
//! [Link Effect] [When Linking] Delete 1 of your opponent's play cost 5 or lower Digimon.
//! [Inherited] (none) / [Security] (none)
//! (no official Q&A)
//!
//! - BT21 App-card convention: the form pieces ("Sup.", "Appmon") + the App attribute ("System")
//!   fold into `traits` — the "System" fold is load-bearing: this card's OWN effect targets
//!   "[System]-trait Digimon", so Dezipmon itself qualifies.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_056::DELETE_PICK;
use crate::decision::prompt::catalog::bt24_056::PROTECT_PICK;

/// A [System], [Life] or [Transmutation] trait card (the OR the AND-only `Filter` can't express).
fn system_life_or_transmutation(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt24_056::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt24_056::TRAIT_EXACT_2.matches(&d)
        || crate::card_query::catalog::bt24_056::TRAIT_EXACT_3.matches(&d)
}

/// `[On Play]`/`[When Digivolving]`: 1 of your [System]/[Life]/[Transmutation] Digimon can't be
/// returned to hands or decks by the opponent's effects until their turn ends.
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i)
                .is_some_and(|d| system_life_or_transmutation(&d))
        })
        .collect();
    // Mandatory ("… can't return 1 of your …") — an empty pool auto-resolves to nothing.
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &PROTECT_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantImmunity {
        targets: vec![target],
        immunity: Immunity::ReturnByOpponentEffects,
        duration: until_their_turn_end(ctx),
    }]))
}

/// `[Link Effect] [When Linking]`: delete 1 opponent Digimon with a play cost of 5 or less.
fn link_when_linking(ctx: &Ctx) -> RunResult {
    // Mandatory — the pick auto-resolves to nothing when no ≤5-cost Digimon exists.
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_play_cost(5),
        false,
        &DELETE_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-056",
    name: "デジップモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),

    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // Printed rainbow circle: any-color 並, cost 2. Form is a trait.
        DigivolveReq {
            traits: &["並"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::COMPRESSION_DECOMPRESSION],
    attribute: Attribute::System,
    form: Form::AppSuper,
    link: Some(LinkReq {
        min_level: None,
        traits: &["アプモン"],
        name: None,
        cost: 2,
        name_exact: None,
        in_text: None,
    }),
    link_dp: 3000,
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Until your opponent's turn ends, their effects can't return 1 of your Digimon with the [System], [Life] or [Transmutation] trait to hands or decks.",
                "【登場時】【進化時】相手のターン終了まで、特徴に「システム」/「ライフ」/「変化」を持つ自分のデジモン1体は相手の効果で手札/デッキに戻らない。",
                "【登場時】【進化時】在對方回合結束前，我方1隻擁有「系統」/「生活」/「變化」特徵的數碼寶貝不會因對方的效果而放回手牌/卡組。",
                "【登场时】【进化时】直到对方的回合结束为止，我方1只拥有“系统”/“生活”/“变化”特征的数码宝贝不会因对方的效果而放回到手牌/卡组。",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[2],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[When Linking]",
                "【リンク時】",
                "【連線時】",
                "【链接时】",
            )),
            text: PromptText::new(
                "[When Linking] Delete 1 of your opponent's play cost 5 or lower Digimon.",
                "【リンク時】登場コスト5以下の相手のデジモン1体を消滅させる。",
                "【連線時】消滅對方1隻登場消耗值5以下的數碼寶貝。",
                "【链接时】消灭对方1只登场费用不高于5的数码宝贝。",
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
            When::WhenLinking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| link_when_linking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SYSMON: CardDef = CardDef {
        number: "T-SYS",
        name: "Sysmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[],
        attribute: Attribute::System,
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    static CHEAP: CardDef = CardDef {
        number: "T-CHP",
        name: "Cheapmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static PRICY: CardDef = CardDef {
        number: "T-PRC",
        name: "Pricymon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // Black Lv.3 digivolve target for the printed line (cost 2).
    static HOST3: CardDef = CardDef {
        number: "T-HOST3",
        name: "Host3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn static_shape() {
        // Both the colored level circle and rainbow form circle are printed.
        assert_eq!(
            CARD.digivolve.len(),
            2,
            "includes the printed rainbow form route"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.level == Some(3) && r.cost == 2)
        );
        assert_eq!(CARD.link_dp, 3000);
        assert_eq!(
            CARD.link.as_ref().map(|l| (l.traits, l.cost)),
            Some((&["アプモン"][..], 2))
        );
        assert!(CARD.properties.contains(&Property::Blocker));
        // The App attribute "System" folds into traits (this card's own effect references it).
        assert!(test_base_traits(&CARD).any(|t| t == "システム"));
        assert!(
            system_life_or_transmutation(&crate::LiveCard::loose(&CARD)),
            "Dezipmon qualifies as its own target"
        );
    }

    // [On Play]: grant the return-immunity to a [System] Digimon; the traitless one is not a target.
    #[test]
    fn on_play_protects_system_digimon() {
        let reg = Registry::new(vec![&CARD, &SYSMON, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT24-056".into()];
        g.players[0].battle.push(inst(1, &["T-SYS"]));
        g.players[0].battle.push(inst(2, &["T-PLN"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        !options.contains(&2),
                        "the traitless Digimon is not a target"
                    );
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let sys = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("sys");
        assert!(
            sys.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Immune(Immunity::ReturnByOpponentEffects))),
            "the [System] Digimon can't be returned by the opponent's effects"
        );
    }

    // [Link Effect] [When Linking]: linking Dezipmon (cost 2) deletes 1 opponent ≤5-cost Digimon;
    // the cost-11 Digimon is never offered.
    #[test]
    fn when_linking_deletes_cheap_opponent() {
        let reg = Registry::new(vec![&CARD, &HOST, &CHEAP, &PRICY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-HOST"]));
        g.players[0].hand = vec!["BT24-056".into()];
        g.players[1].battle.push(inst(10, &["T-CHP"]));
        g.players[1].battle.push(inst(11, &["T-PRC"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "only the ≤5-cost Digimon is offered");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 3, "link cost 2 paid (5 → 3)");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the cheap Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the pricy one survived"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.links().len() == 1),
            "Dezipmon linked to the host"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            4000 + 3000,
            "[Link DP] +3000"
        );
    }

    // Box coverage: [When Digivolving] (effect[1], same body as [On Play]) — digivolving
    // into Dezipmon protects a [System] Digimon from the opponent's return effects.
    #[test]
    fn when_digivolving_protects_system_digimon() {
        let reg = Registry::new(vec![&CARD, &HOST3, &SYSMON, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-HOST3"]));
        g.players[0].hand = vec!["BT24-056".into()];
        g.players[0].battle.push(inst(2, &["T-SYS"]));
        g.players[0].battle.push(inst(3, &["T-PLN"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        !options.contains(&3),
                        "the traitless Digimon is not a target"
                    );
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let sys = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("sys");
        assert!(
            sys.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Immune(Immunity::ReturnByOpponentEffects))),
            "the [System] Digimon can't be returned by the opponent's effects"
        );
    }
}
