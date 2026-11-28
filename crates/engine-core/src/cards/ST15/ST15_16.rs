//! ST15-16 Trident Arm（トライデントアーム） — Black Option, play cost 6.
//! Effect: [Main] ＜De-Digivolve 3＞ 1 of your opponent's Digimon. Then, until the end of your
//!         opponent's turn, 1 of your opponent's Digimon gains "[Start of Your Main Phase] This
//!         Digimon attacks."
//! Inherited: (none)
//! Security: [Security] ＜De-Digivolve 3＞ 1 of your opponent's Digimon.
//!
//! - effect[1] `[Security]`: ＜De-Digivolve 3＞ only (no grant).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st15_16::DE_DIGIVOLVE_TARGET;
use crate::decision::prompt::catalog::st15_16::GRANT_ATTACK_TARGET;

fn de_digivolve_one_opp(ctx: &Ctx) -> Result<Option<Op>, NeedDecision> {
    Ok(ctx
        .pick_digimon_prompt(Filter::opponent_digimon(), false, &DE_DIGIVOLVE_TARGET)?
        .map(|iid| Op::DeDigivolve { iid, max: 3 }))
}

fn main_effect(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if let Some(op) = de_digivolve_one_opp(ctx)? {
        ops.push(op);
    }
    let after = |ctx: &Ctx| {
        let mut ops = Vec::new();
        // "Then, until the end of your opponent's turn, 1 of your opponent's Digimon gains
        // '[Start of Your Main Phase] This Digimon attacks.'" — grant effect[2] onto the chosen
        // opponent Digimon (the GrantEffect handler allows targeting either side).
        if let Some(t) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &GRANT_ATTACK_TARGET)?
        {
            ops.push(Op::GrantEffect {
                targets: vec![t],
                source: "ST15-16".to_string(),
                effect_idx: 2, // the granted "This Digimon attacks" body below
                expires: Duration::UntilNextTurn,
            });
        }
        Ok(Outcome::Sequence(ops))
    };
    if ops.is_empty() {
        after(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, move |ctx, _| after(ctx)))
    }
}

fn security_effect(ctx: &Ctx) -> RunResult {
    Ok(match de_digivolve_one_opp(ctx)? {
        Some(op) => Outcome::Sequence(vec![op]),
        None => Outcome::Nothing,
    })
}

fn granted_attacks(ctx: &Ctx) -> RunResult {
    match ctx.self_iid.clone() {
        Some(host) => Ok(Outcome::Sequence(vec![Op::ForceAttack {
            attacker: host,
            end_of_turn: false,
            suspend: true,
            digimon_only: false,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "ST15-16",
    name: "トライデントアーム",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(6),
    effect_texts: &[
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
                "[Main] ＜De-Digivolve 3＞ 1 of your opponent's Digimon. Then, until the end of your opponent's turn, 1 of your opponent's Digimon gains \"[Start of Your Main Phase] This Digimon attacks.\"",
                "【メイン】相手のデジモン1体を≪退化3≫。その後、相手のターン終了まで、相手のデジモン1体に「【自分のメインフェイズ開始時】このデジモンでアタックする。」の効果を与える。",
                "【主要】將對方1隻數碼寶貝《退化3》。之後，在對方回合結束前，造成對方1隻數碼寶貝「【我方主要階段開始時】使用此數碼寶貝進行攻擊。」的效果。",
                "【主要】将对方的1只数码宝贝《退化3》。此后，直到对方的回合结束为止，给与对方的1只数码宝贝“【我方的主要阶段开始时】用此数码宝贝进行攻击。”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] ＜De-Digivolve 3＞ 1 of your opponent's Digimon. (Trash up to 3 cards from the top. You can't trash past level 3 cards.)",
                "【セキュリティ】相手のデジモン1体を≪退化3≫（重ねられているカードを上から3枚まで破棄する。Lv.3のカード以降は破棄できない）。",
                "【安全區】將對方1隻數碼寶貝《退化3》（從最上面開始廢除至多3張重疊的卡片。Lv.3以下的卡片無法廢除）。",
                "【安防】将对方的1只数码宝贝《退化3》（丢弃重叠在对方数码宝贝最上方的最多3张卡牌。无法丢弃等级不高于Lv.3的卡牌）。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[2],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] This Digimon attacks.",
                "【自分のメインフェイズ開始時】このデジモンでアタックする。",
                "【我方主要階段開始時】使用此數碼寶貝進行攻擊。",
                "【我方的主要阶段开始时】用此数码宝贝进行攻击。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_effect(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_effect(ctx),
            },
        ),
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_attacks(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE3: CardDef = CardDef {
        number: "T-BASE3",
        name: "Base3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static MINE: CardDef = CardDef {
        number: "T-MINE",
        name: "Minemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn main_de_digivolves_and_grants_forced_attack() {
        let reg = Registry::new(vec![&CARD, &BASE3, &LV5, &MINE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].hand = vec!["ST15-16".into()];
        // A black p0 Digimon so the §4-22 black colour requirement for the Option is met.
        g.players[0].battle.push(stack_of(9, &["T-MINE"]));
        // Two opponent Digimon so BOTH the De-Digivolve pick and the grant pick are real choices
        // (a single option would auto-resolve). iid 1 is a Lv.5 stacked on a Lv.3.
        g.players[1].battle.push(stack_of(1, &["T-BASE3", "T-LV5"]));
        g.players[1].battle.push(stack_of(2, &["T-MINE"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // De-Digivolve target = iid 1.
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![1])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.game().players[1].battle[0].stack(),
            &["T-BASE3".to_string()],
            "de-digivolve before the grant question"
        );
        // Grant the forced-attack to iid 1.
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("alive");
        // De-Digivolve trashed the Lv.5 top → now the Lv.3 base.
        assert_eq!(opp.stack_top().map(String::as_str), Some("T-BASE3"));
        // The granted "This Digimon attacks" body is installed (effect_idx 2 of ST15-16).
        assert!(
            opp.installed()
                .iter()
                .any(|i| i.source == "ST15-16" && i.effect_idx == 2)
        );
    }

    #[test]
    fn granted_digimon_is_forced_to_attack_on_opponents_main_phase() {
        // The grant installed onto p1's Digimon; when p1's turn reaches Main, A1 fires
        // [Start of Your Main Phase] → ForceAttack. p1 has no other legal target → it attacks the
        // player (p0), and with p0 holding no security, p1 wins.
        let reg = Registry::new(vec![&CARD, &MINE]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn
        g.phase = Phase::Breeding; // advancing lands on Main → fires [Start of Your Main Phase]
        g.turn_count = 3;
        let mut atk = stack_of(1, &["T-MINE"]);
        atk.installed_mut().push(Installed {
            display_origin: None,
            id: 0,
            granter: None,
            granted_source: None,
            source: "ST15-16".to_string(),
            effect_idx: 2,
            expires: crate::DurationData::UntilNextTurn,
        });
        atk.played_this_turn = false; // can attack
        g.players[1].battle.push(atk);
        // p0 has no security → the forced player-attack wins for p1.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        while r == StepResult::AwaitDecision {
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                // §16-12: declare the full peel (what the engine used to do on its own).
                Some(DecisionKind::ChooseNumber { max, .. }) => {
                    e.answer_choice(Answer::Number(max))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.winner(),
            Some(1),
            "forced attack on a 0-security player wins for p1"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "attacker suspended"
        );
    }

    #[test]
    fn security_only_de_digivolves() {
        let reg = Registry::new(vec![&CARD, &BASE3, &LV5, &MINE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["T-MINE"])); // p0 attacker
        g.players[1].security = vec!["ST15-16".into()];
        g.players[0].battle.push(stack_of(2, &["T-BASE3", "T-LV5"])); // NOT a valid target (p0's own)
        // p1's Digimon to de-digivolve (the security effect targets p1's OPPONENT = p0). Wait — the
        // Security card is p1's; "your opponent" from p1's POV is p0. So De-Digivolve targets p0.
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        // p1's [Security] ＜De-Digivolve 3＞ targets p0's Digimon (iid 2). Then NO grant pick follows.
        let mut r = e.answer_choice(Answer::Iids(vec![2]));
        while r == StepResult::AwaitDecision {
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                // §16-12: declare the full peel (what the engine used to do on its own).
                Some(DecisionKind::ChooseNumber { max, .. }) => {
                    e.answer_choice(Answer::Number(max))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let p0d = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("alive");
        assert_eq!(
            p0d.stack_top().map(String::as_str),
            Some("T-BASE3"),
            "de-digivolved"
        );
        // No granted forced-attack effect was installed (Security has no grant clause).
        assert!(p0d.installed().is_empty(), "security box grants nothing");
    }
}
