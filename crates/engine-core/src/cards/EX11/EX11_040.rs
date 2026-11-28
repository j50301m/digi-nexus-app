//! EX11-040 Mulemon（ミュールモン） — Digimon / Black / Lv.4 / DP 5000 / play 5 / Champion / Vaccine /
//!   [Machine]/[LIBERATOR].
//! Number: EX11-040 · Name: Mulemon · Card Type: Digimon · Colour: Black · Level: 4 · DP: 5000 ·
//!   Cost: 5 · Attribute: Vaccine · Form: Champion · Traits: [Machine]/[LIBERATOR].
//! Digivolve: Black Lv.3: Cost 2.
//!   [Special Digivolution Condition] [Digivolve] [Maquinamon]: Cost 2 (bare name, §2-3-1-2).
//! [Effect]
//!   [On Play] [When Digivolving] You may link 1 [Maquinamon] from your hand or this Digimon's
//!     digivolution cards to 1 of your Digimon without paying the cost.
//!   [Your Turn] [Once Per Turn] When this Digimon gets linked, if you have 1 or fewer Tamers, you may
//!     play 1 [Unchained] from your hand or trash without paying the cost.
//! [Inherited]
//!   ＜Reboot＞ (This Digimon also unsuspends in your opponent's unsuspend phase.)
//! [Security] (none)
//!
//! Q&A references: Q5866, Q5832.

use crate::card_query::catalog::ex11_040 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_040::LINK_CARD_PICK;
use crate::decision::prompt::catalog::ex11_040::LINK_GATE;
use crate::decision::prompt::catalog::ex11_040::LINK_HOST_PICK;
use crate::decision::prompt::catalog::ex11_040::PLAY_GATE;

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

/// `[On Play]`/`[When Digivolving]`: gated free link of a [Maquinamon] (hand / own digivolution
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
    number: "EX11-040",
    name: "ミュールモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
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
        // [Special Digivolution Condition] [Digivolve] [Maquinamon]: Cost 2 (bare name, no colour gate).
        DigivolveReq {
            cost: 2,
            name_exact: Some("マキナモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MACHINE, crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may link 1 [Maquinamon] from your hand or this Digimon's digivolution cards to 1 of your Digimon without paying the cost.",
                "【登場時】【進化時】自分の手札かこのデジモンの進化元から、「マキナモン」1枚を自分のデジモン1体にコストを支払わずにリンクできる。",
                "【登場時】【進化時】從我方手牌中或從此數碼寶貝的進化元中，1張「瑪奇納獸」不需耗費消耗值即可與我方1隻數碼寶貝連線。",
                "【登场时】【进化时】可以从我方手牌中或此数码宝贝的进化源中，不支付费用将1张“玛机那兽”与我方1只数码宝贝链接。",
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
            When::OnPlay,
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
        // Inherited ＜Reboot＞: the top wearing a buried Mulemon also unsuspends in the opponent's
        // unsuspend phase.
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Reboot)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Maquinamon]-named card with a ＜Link＞ box (hosts onto anything).
    static MAQUINA: CardDef = CardDef {
        number: "T-MAQ",
        name: "マキナモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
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
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // [Unchained] is a TAMER (EX11-070) — a playable permanent, which is what "play 1 [Unchained]"
    // needs to mean.
    static UNCHAINED: CardDef = CardDef {
        number: "T-UNCH",
        name: "アンチェイン",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Sometamer",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A plain Black Lv.3 digivolve source: exactly ONE cost line qualifies (a [Maquinamon] source
    // would match the SDC too and raise a cost-line `ChooseMode`).
    static SRC3: CardDef = CardDef {
        number: "T-S3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TOP6: CardDef = CardDef {
        number: "T-TOP6",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], links: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
            .with_links(links.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 40;
        g
    }

    fn reg() -> Registry {
        Registry::new(vec![
            &CARD, &MAQUINA, &HOST, &UNCHAINED, &TAMER, &SRC3, &TOP6,
        ])
    }

    // effect[0] [On Play]: the [Maquinamon] leaves the hand and becomes a link card on the chosen
    // host, with no memory paid for it.
    #[test]
    fn links_maquinamon_from_hand_free() {
        let reg = reg();
        let mut g = base();
        g.players[0].battle.push(inst(2, &["T-HOST"], &[]));
        g.players[0].hand = vec!["EX11-040".into(), "T-MAQ".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Indices(vec![0, 1])],
        );
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the host");
        assert_eq!(host.links(), vec!["T-MAQ".to_string()]);
        assert!(c.players[0].hand.is_empty());
        assert_eq!(
            c.memory,
            8 - 5,
            "only Mulemon's play cost — the ＜Link＞ cost 2 was waived"
        );
    }

    // effect[1] [When Digivolving] linking to MULEMON ITSELF chains into effect[2]: "when this
    // Digimon gets linked" with ≤1 Tamer free-plays an [Unchained] out of the trash.
    #[test]
    fn when_linked_plays_unchained_free() {
        let reg = reg();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-S3"], &[]));
        g.players[0].hand = vec!["EX11-040".into(), "T-MAQ".into()];
        g.players[0].deck = vec!["T-HOST".into(); 3]; // §8-1-3 digivolve draw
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
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0, 1])))), // Maquinamon and Mulemon
                Answer::Indices(vec![0]), // the [Unchained] in the trash
            ],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("ミュールモン");
        assert_eq!(me.links(), vec!["T-MAQ".to_string()]);
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-UNCH")),
            "[Unchained] entered play from the trash"
        );
        assert!(c.players[0].trash.is_empty());
        assert_eq!(
            c.memory,
            8 - 2,
            "only the digivolve cost — both the link and the [Unchained] were free"
        );
    }

    // "if you have 1 or fewer Tamers": with two out, the linked clause stays silent.
    #[test]
    fn no_play_with_two_tamers() {
        let reg = reg();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-S3"], &[]));
        g.players[0].battle.push(inst(5, &["T-TAM"], &[]));
        g.players[0].battle.push(inst(6, &["T-TAM"], &[]));
        g.players[0].hand = vec!["EX11-040".into(), "T-MAQ".into()];
        g.players[0].deck = vec!["T-HOST".into(); 3];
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
        let c = e.committed();
        assert_eq!(
            c.players[0].trash,
            vec!["T-UNCH".to_string()],
            "the [Unchained] stayed in the trash"
        );
    }

    // Inherited ＜Reboot＞: the top wearing a buried Mulemon has ＜Reboot＞.
    #[test]
    fn inherited_reboot() {
        let reg = Registry::new(vec![&CARD, &TOP6]);
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["EX11-040", "T-TOP6"], &[]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Reboot),
            "inherited ＜Reboot＞"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Reboot);
    }
}
