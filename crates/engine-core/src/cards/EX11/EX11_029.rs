//! EX11-029 Turbomon（ターボモン） — Digimon / Green / Lv.4 / DP 5000 / play 5 / Champion / Virus /
//!   [Beast]/[LIBERATOR].
//! Digivolve: Green Lv.3: Cost 2.
//!   [Special Digivolution Condition] [Digivolve] [Maquinamon]: Cost 2 (bare name, §2-3-1-2).
//! [Effect]
//!   [When Moving] [When Digivolving] You may link 1 [Maquinamon] from your hand or this Digimon's
//!     digivolution cards to 1 of your Digimon without paying the cost.
//!   [Your Turn] [Once Per Turn] When this Digimon gets linked, if you have 1 or fewer Tamers, you
//!     may play 1 [Unchained] from your hand or trash without paying the cost.
//! [Inherited Effect]
//!   ＜Piercing＞
//! [Security] (none)
//!
//! Q&A references: Q5832.

use crate::card_query::catalog::ex11_029 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_029::LINK_CARD_PICK;
use crate::decision::prompt::catalog::ex11_029::LINK_GATE;
use crate::decision::prompt::catalog::ex11_029::LINK_HOST_PICK;
use crate::decision::prompt::catalog::ex11_029::PLAY_GATE;

/// "1 [Maquinamon]" (a card whose name IS Maquinamon, alias-aware) with a ＜Link＞ box — the link
/// candidate ("[Maquinamon]" is a bare-bracket NAME reference, so `name_is`, NOT "in text").
fn maquinamon_link_card(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_MAQUINAMON.matches(&d) && d.link().is_some()
}

/// "1 [Unchained]" — a card named Unchained (bare-bracket name).
fn is_unchained(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_2.matches(&d)
}

/// The controller's non-facedown battle-area Tamer count ("if you have 1 or fewer Tamers").
fn own_tamer_count(ctx: &Ctx) -> usize {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .count()
}

/// `[When Moving]`/`[When Digivolving]`: gated free link of a [Maquinamon] (hand / own digivolution
/// cards) to 1 of your Digimon.
fn link_maquinamon_free(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;

    let hosts: Vec<Iid> = ctx.all_digimons(Filter::your_digimon());
    if hosts.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let mut cands: Vec<(LinkCandidate, CardId)> = Vec::new();
    // Hand sources.
    for (i, c) in ctx.game.own_hand().iter().enumerate() {
        if ctx.registry.get(c).is_some_and(maquinamon_link_card)
            && hosts.iter().any(|h| ctx.link_condition_ok(c, p, h))
        {
            cands.push((LinkCandidate::Hand(i), c.clone()));
        }
    }
    // This Digimon's own digivolution cards (M19 SourceStack), below the top only.
    if let Some(me) = ctx.self_iid.clone()
        && let Some(inst) = ctx.game.instance(&me)
    {
        for (si, source_id, _d) in inst.under_cards_with_ids(ctx.registry) {
            let c = &source_id.to_string();
            if ctx.registry.get(c).is_some_and(maquinamon_link_card)
                && hosts.iter().any(|h| ctx.link_condition_ok(c, p, h))
            {
                cands.push((
                    LinkCandidate::SourceStack {
                        src: me.clone(),
                        stack_idx: si,
                    },
                    c.clone(),
                ));
            }
        }
    }
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&LINK_GATE, |ctx| {
        let requests: Vec<_> = cands.iter().map(|(source, _)| source.clone()).collect();
        let pairs: Vec<_> = cands
            .iter()
            .enumerate()
            .flat_map(|(index, (_, card))| {
                hosts
                    .iter()
                    .filter(|&host| ctx.link_condition_ok(card, p, host))
                    .map(move |host| (index, host.clone()))
            })
            .collect();
        let Some((source, host)) = ctx.choose_link_pair_prompt(
            ctx.self_iid.clone(),
            &requests,
            &pairs,
            &LINK_CARD_PICK,
            &LINK_HOST_PICK,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::LinkCardWithPayment {
            host,
            source,
            payment: Payment::WithoutPaying, // 「コストを支払わずに」
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[Your Turn][Once Per Turn]`: when THIS Digimon gets linked, if ≤1 Tamer → free-play 1 [Unchained]
/// from hand or trash.
fn when_linked_play_unchained(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::Linked { ref members } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| Some(m.host.clone()) == ctx.self_iid.clone())
    {
        return Ok(Outcome::Nothing);
    }
    if own_tamer_count(ctx) > 1 {
        return Ok(Outcome::Nothing); // "if you have 1 or fewer Tamers"
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Hand, Zone::Trash], is_unchained, &PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "EX11-029",
    name: "ターボモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Champion,
    // Lv.4, off the printed card. It read Lv.5 here, which disagreed with its own Champion form.
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Maquinamon]: Cost 2 (bare name, no colour gate).
        DigivolveReq {
            cost: 2,
            name_exact: Some("マキナモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Moving] [When Digivolving]",
                "【移動時】【進化時】",
                "【移動時】【進化時】",
                "【移动时】【进化时】",
            )),
            text: PromptText::new(
                "[When Moving] [When Digivolving] You may link 1 [Maquinamon] from your hand or this Digimon's digivolution cards to 1 of your Digimon without paying the cost.",
                "【移動時】【進化時】自分の手札かこのデジモンの進化元から、「マキナモン」1枚を自分のデジモン1体にコストを支払わずにリンクできる。",
                "【移動時】【進化時】從我方手牌中或此數碼寶貝的進化元中，1張「瑪奇納獸」不需耗費消耗值即可與我方1隻數碼寶貝連線。",
                "【移动时】【进化时】可以从我方手牌中或此数码宝贝的进化源中，不支付费用将1张“玛机那兽”与我方1只数码宝贝链接。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When this Digimon gets linked, if you have 1 or fewer Tamers, you may play 1 [Unchained] from your hand or trash without paying the cost.",
                "【自分のターン】[ターンに1回]このデジモンがリンクしたとき、自分のテイマーが1体以下なら、自分の手札/トラッシュから、「アンチェイン」1枚をコストを支払わずに登場できる。",
                "【我方回合】［每回合1次］此數碼寶貝連線時，若我方馴獸師在1隻以下，從我方手牌/廢卡區中，1張「安琴恩」不需耗費消耗值即可登場。",
                "【我方的回合】[每回合1次]当此数码宝贝进行链接时，若我方场上存在的驯兽师不多于1张，则可以从我方的手牌/废弃区中，不支付费用登场1张“安琴恩”。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenMoving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| link_maquinamon_free(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| link_maquinamon_free(ctx),
            },
        ),
        Effect::new(
            When::AnyLinked,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_linked_play_unchained(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        // Inherited ＜Piercing＞: the top wearing a buried Turbomon has ＜Piercing＞.
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Piercing)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Maquinamon]-named card with a ＜Link＞ box whose condition hosts onto anything (empty).
    static MAQUINA: CardDef = CardDef {
        number: "T-MAQ",
        name: "マキナモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        link: Some(LinkReq {
            min_level: None,
            traits: &[],
            name: None,
            cost: 2,
            name_exact: None,
            in_text: None,
        }),
        ..CardDef::EMPTY
    };
    // The host to link onto.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // EX11-070 [Unchained] is a TAMER — the fixture matches, so "play 1 [Unchained]" can land it.
    static UNCHAINED: CardDef = CardDef {
        number: "T-UNCH",
        name: "アンチェイン",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TOP6: CardDef = CardDef {
        number: "T-TOP6",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], links: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
            .with_links(links.iter().map(|c| c.to_string()).collect())
    }

    // A plain green Lv.3 digivolve base: not named Maquinamon, so only the colour line fits and the
    // engine never has to ask which cost to pay.
    static GREEN3: CardDef = CardDef {
        number: "T-G3",
        name: "Greenthreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &MAQUINA, &HOST, &UNCHAINED, &TOP6, &GREEN3])
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].deck = vec!["T-G3".into(); 4]; // §8-1-3 digivolve draw
        g
    }

    // [When Digivolving]: free-link a [Maquinamon] from hand onto ANOTHER of your Digimon. The link
    // pays nothing, and because the host is not Turbomon its own "when this Digimon gets linked" box
    // stays asleep.
    #[test]
    fn when_digivolving_links_maquinamon_from_hand() {
        let reg = reg();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-G3"], &[]));
        g.players[0].battle.push(inst(2, &["T-HOST"], &[]));
        g.players[0].hand = vec!["EX11-029".into(), "T-MAQ".into()];
        g.players[0].trash = vec!["T-UNCH".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Indices(vec![0, 2])],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.links().to_vec()),
            Some(vec!["T-MAQ".to_string()]),
            "the [Maquinamon] is linked to the chosen host"
        );
        assert_eq!(
            c.players[0].trash,
            vec!["T-UNCH".to_string()],
            "the linked host is not Turbomon, so no [Unchained] came out"
        );
        assert_eq!(
            c.memory,
            8 - 2,
            "only the digivolve cost — the link was free"
        );
    }

    // Linking onto TURBOMON itself chains into the [Your Turn][OPT] box: with ≤1 Tamer, 1 [Unchained]
    // is played from the trash for free.
    #[test]
    fn linking_self_plays_unchained_free() {
        let reg = reg();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-G3"], &[]));
        g.players[0].hand = vec!["EX11-029".into(), "T-MAQ".into()];
        g.players[0].trash = vec!["T-UNCH".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0, 1])))), // source and Turbomon
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))),
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.links().to_vec()),
            Some(vec!["T-MAQ".to_string()]),
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-UNCH".to_string()]),
            "[Unchained] came out of the trash"
        );
        assert!(c.players[0].trash.is_empty());
        assert_eq!(c.memory, 8 - 2, "both the link and the play were free");
    }

    // "if you have 1 or fewer Tamers": with two Tamers already out, the linked-self box does not
    // activate and no question about it is raised.
    #[test]
    fn linking_self_with_two_tamers_plays_nothing() {
        let reg = reg();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-G3"], &[]));
        g.players[0].battle.push(inst(3, &["T-UNCH"], &[]));
        g.players[0].battle.push(inst(4, &["T-UNCH"], &[]));
        g.players[0].hand = vec!["EX11-029".into(), "T-MAQ".into()];
        g.players[0].trash = vec!["T-UNCH".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Indices(vec![0, 1])],
        );
        assert_eq!(
            e.committed().players[0].trash,
            vec!["T-UNCH".to_string()],
            "nothing left the trash"
        );
    }

    // [When Moving]: the §6-4 breeding→battle promotion runs the same link body.
    #[test]
    fn when_moving_links_maquinamon_from_hand() {
        let reg = reg();
        let mut g = base();
        g.phase = Phase::Breeding;
        g.players[0].battle.push(inst(2, &["T-HOST"], &[]));
        g.players[0].breeding.push(inst(7, &["EX11-029"], &[]));
        g.players[0].hand = vec!["T-MAQ".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::AdvancePhase,
            // The §6-4 choice with an empty egg deck is [nothing, move]; then the link questions.
            &[Answer::Number(1), Answer::Indices(vec![0, 1])],
        );
        let c = e.committed();
        assert!(
            c.players[0].breeding.is_empty(),
            "it moved to the battle area"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.links().to_vec()),
            Some(vec!["T-MAQ".to_string()]),
        );
        assert_eq!(c.memory, 8, "the link was free");
    }

    // Inherited ＜Piercing＞: the top wearing a buried Turbomon has ＜Piercing＞.
    #[test]
    fn inherited_piercing() {
        let reg = Registry::new(vec![&CARD, &TOP6]);
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["EX11-029", "T-TOP6"], &[]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "inherited ＜Piercing＞"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Piercing);
    }
}
