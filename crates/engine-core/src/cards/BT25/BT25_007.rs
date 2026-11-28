//! BT25-007 Gatchmon（ガッチモン） — digimon / red / Lv.3 / DP 2000 / play 3 / Stnd./Appmon / Social / [Search].
//! Digivolve: colors red; cost 0; level 2.
//! Effect: [特殊進化] 〔進化〕特徴「アプモン」を持つLv.2:コスト0
//! 【登場時】自分のデッキの上から3枚オープンする。その中の特徴「アプモン」を持つカード1枚と特徴「ソーシャル」/「ツール」/「再起動」/「創造」を持つカード1枚を手札に加える。残りはデッキの下に戻す。
//! [リンクDP] DP+2000
//! [リンク条件] 〈リンク〉特徴「アプモン」:コスト1（手札/バトルエリアから、このカードをバトルエリアの指定のデジモンに横向きで差し込む）
//! [リンク中効果] 【リンク時】DP3000以下の相手のデジモン1体を消滅させる。
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt25_007::GROUP_APPMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt25_007::GROUP_ATTR;

use crate::decision::prompt::catalog::bt25_007::ADD_APPMON;
use crate::decision::prompt::catalog::bt25_007::ADD_ATTR;
use crate::decision::prompt::catalog::bt25_007::DELETE_PICK;

/// `[On Play]`: reveal top 3 — add 1 [Appmon] card + 1 [Social]/[Tool]/[Reboot]/[Creation]
/// card to the hand, rest to the deck bottom.
fn on_play_reveal(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // ONE window: group A "1 [Appmon] trait card", group B "1 [Social], [Tool],
            // [Reboot] or [Creation] trait card" — "one physical card can't fill both adds" is the
            // window's unconditional cross-role exclusion.
            let app_offsets = revealed_offsets_where(&reveal, |d| {
                crate::card_query::catalog::bt25_007::TRAIT_EXACT_1.matches(&d)
            });
            let attr_offsets = revealed_offsets_where(&reveal, |d| {
                crate::card_query::catalog::bt25_007::TRAIT_EXACT_2.matches(&d)
                    || crate::card_query::catalog::bt25_007::TRAIT_EXACT_3.matches(&d)
                    || crate::card_query::catalog::bt25_007::TRAIT_EXACT_4.matches(&d)
                    || crate::card_query::catalog::bt25_007::TRAIT_EXACT_5.matches(&d)
            });
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: ADD_APPMON.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_APPMON.clone()),
                            eligible: app_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_ATTR.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_ATTR.clone()),
                            eligible: attr_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            let mut to_hand_offsets: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
            to_hand_offsets.extend(sets.get(1).cloned().unwrap_or_default());
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

/// `[Link Effect] [When Linking]`: delete 1 of the opponent's Digimon with 3000 DP or less.
fn when_linking_delete(ctx: &Ctx) -> RunResult {
    let targets = ctx.all_digimons(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(3000_i32).plus(ctx.dp_deletion_cap_bonus())),
    );
    if targets.is_empty() {
        return Ok(Outcome::Nothing); // no legal target — the clause fizzles
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(targets, 1, 1, &DELETE_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-007",
    name: "ガッチモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[Appmon] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            traits: &["アプモン"],
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::SEARCH],
    attribute: Attribute::Social,
    form: Form::AppStandard,
    link: Some(LinkReq {
        min_level: None,
        traits: &["アプモン"],
        name: None,
        cost: 1,
        name_exact: None,
        in_text: None,
    }),
    link_dp: 2000,
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 3 cards of your deck. Add 1 [Appmon] trait card and 1 [Social], [Tool], [Reboot] or [Creation] trait card among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴「アプモン」を持つカード1枚と特徴「ソーシャル」/「ツール」/「再起動」/「創造」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「APP獸」特徵的卡片和1張擁有「社交」/「工具」/「重新啟動」/「創造」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“应用兽”特征的卡牌和1张拥有“社交”/“工具”/“重启”/“创造”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[1],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[When Linking]",
                "【リンク時】",
                "【連線時】",
                "【链接时】",
            )),
            text: PromptText::new(
                "[When Linking] Delete 1 of your opponent's Digimon with 3000 DP or less.",
                "【リンク時】DP3000以下の相手のデジモン1体を消滅させる。",
                "【連線時】消滅對方1隻DP值3000以下的數碼寶貝。",
                "【链接时】消灭对方1只DP不高于3000的数码宝贝。",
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
                run: |ctx| on_play_reveal(ctx),
            },
        ),
        // [Link Effect] [When Linking]: delete 1 opponent Digimon with ≤3000 DP.
        Effect::new(
            When::WhenLinking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_linking_delete(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static APP: CardDef = CardDef {
        number: "T-APP",
        name: "Appmonmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    static SOC: CardDef = CardDef {
        number: "T-SOC",
        name: "Socmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[],
        attribute: Attribute::Social,
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Opponent Digimon: one deletable (≤3000), one too big.
    static OPP_LOW: CardDef = CardDef {
        number: "T-LOW",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_HIGH: CardDef = CardDef {
        number: "T-HIGH",
        name: "Highmon",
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

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g
    }

    // [On Play]: reveal 3 — one [Appmon] + one [Social] to hand, rest to the bottom.
    #[test]
    fn on_play_adds_appmon_and_attribute_card() {
        let reg = Registry::new(vec![&CARD, &APP, &SOC, &FILL]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-007".into()];
        // deck tail = top: reveal window (top→down) = APP, SOC, FILL.
        g.players[0].deck = vec!["T-FILL".into(), "T-SOC".into(), "T-APP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                Some(DecisionKind::ChooseRevealedRoles { roles, .. }) => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                Some(DecisionKind::ChoosePendingEffect { options }) => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-APP"),
            "added the [Appmon] card"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-SOC"),
            "added the [Social] card"
        );
        assert_eq!(
            c.players[0].deck.len(),
            1,
            "the lone non-match at the bottom"
        );
    }

    // [On Play] with no matching cards: nothing added, all 3 to the bottom, no pause.
    #[test]
    fn on_play_without_candidates_returns_all() {
        let reg = Registry::new(vec![&CARD, &APP, &SOC, &FILL]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-007".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "no candidates — no pick pauses"
        );
        let c = e.committed();
        assert!(c.players[0].hand.is_empty(), "nothing added");
        assert_eq!(c.players[0].deck.len(), 3, "all revealed cards returned");
    }

    // [When Linking]: Gatchmon linked from hand onto an [Appmon] host → the ≤3000 DP opponent
    // Digimon is deleted (the 5000 one is not a legal target).
    #[test]
    fn when_linking_deletes_low_dp_opponent() {
        let reg = Registry::new(vec![&CARD, &APP, &OPP_LOW, &OPP_HIGH]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-APP"])); // the [Appmon] link host
        g.players[1].battle.push(inst(2, &["T-LOW"]));
        g.players[1].battle.push(inst(3, &["T-HIGH"]));
        g.players[0].hand = vec!["BT25-007".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                Some(DecisionKind::ChooseDigimon { options, .. }) => {
                    assert_eq!(options, vec![2], "only the ≤3000 DP Digimon is a target");
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                Some(DecisionKind::ChoosePendingEffect { options }) => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "the 3000 DP Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 3),
            "the 5000 DP Digimon survived"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.links(),
            vec!["BT25-007".to_string()],
            "Gatchmon linked to the host"
        );
        assert_eq!(c.memory, 4, "link cost 1 paid");
    }
}
