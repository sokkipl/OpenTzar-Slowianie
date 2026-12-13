"""Assemble the private native editor sources in a fresh directory.

Usage: python scripts/assemble_editor_wmp.py PATH
Then run cargo build --locked --release --bin retzar in PATH/src.
"""
import hashlib
from pathlib import Path
import shutil
import subprocess
import sys
import zipfile

repo = Path(__file__).resolve().parents[1]
target = Path(sys.argv[1]).resolve()
archives = [
    ("OpenTzar_TEST19_CMD_ZRODLA.zip", "69b01cb5d79ad50bf8c9a3cef0c2cc578ff696963e7e4796ea1d260c0136af97", target),
    ("fixes/test20-update.zip", None, target),
    ("OpenTzar_Chlop_Slowian_kandydat.zip", "ba5ba09ff1a6df10193b5be5a7fa575e3e3cfcc8f02841c94f0fc4a521cb575c", target / "peon"),
]
target.mkdir(parents=True, exist_ok=False)
for name, expected, destination in archives:
    path = repo / name
    if expected and hashlib.sha256(path.read_bytes()).hexdigest() != expected:
        raise ValueError(f"Unexpected source archive: {name}")
    with zipfile.ZipFile(path) as source:
        source.extractall(destination)
engine = target / "src"
shutil.copytree(repo / "fixes/test20.1/src", engine / "src", dirs_exist_ok=True)
peon = target / "peon"
for args in [
    [peon / "apply.py", engine],
    [peon / "apply.py", engine, "--apply"],
    [repo / "scripts/verify_editor_worker.py", engine, peon],
    [repo / "scripts/install_native_editor.py", engine],
]:
    subprocess.run([sys.executable, *args], check=True)


# Pin the published animation overlay used by Astra TEST02. Applying it only to
# the packaged files would leave the executable's fallback assets on TEST20.1.
b3 = repo / "release-b3/B3_Studio.zip"
if hashlib.sha256(b3.read_bytes()).hexdigest() != "d3c9190e13698e4aadccef62b8b8d71afc9d49b55b691d3a6cc7afa87064606c":
    raise ValueError("Unexpected B3 animation archive")
with zipfile.ZipFile(b3) as archive:
    for entry in archive.infolist():
        if not entry.filename.startswith("files/") or entry.is_dir():
            continue
        asset = engine / entry.filename.removeprefix("files/")
        if not asset.is_file() or not asset.resolve().is_relative_to(engine):
            raise ValueError(f"Missing registered B3 resource: {entry.filename}")
        asset.write_bytes(archive.read(entry))

# Apply the movement changes to the assembled engine, after the source overlays.
movement = repo / "fixes/pathfinding"
baseline = sys.argv[2:] == ["--pathfinding-baseline"]
args = ["git", "apply", "--no-index"]
if baseline:
    args.append("--include=src/gameplay/pathing_stress_tests.rs")
    with (engine / "src/gameplay.rs").open("a", encoding="utf-8") as source:
        source.write("\n#[cfg(test)]\nmod villagers_regression;\n")
else:
    shutil.copyfile(movement / "ground_move.rs", engine / "src/gameplay/ground_move.rs")
subprocess.run([*args, str(movement / "ground-movement.patch")], cwd=engine, check=True)
shutil.copyfile(movement / "villagers_regression.rs", engine / "src/gameplay/villagers_regression.rs")

# Slavic unit animation replacement after the pinned B3 and movement overlays.
assets14 = repo / 'scripts/slavic14.zip'
if hashlib.sha256(assets14.read_bytes()).hexdigest() != '39162f0ad100b3bde0cfe04fd65c313ec90a1585e91f50587cf31ce1c6ccaad6':
    raise ValueError("Invalid unit patch")
expected14 = {'art/army/heavyhorse_attack.rle': '2bdddf7e663d1c5671877f4d9b967ff94957eef97bfb5cb734f3b0f9fce1da95', 'art/army/heavyhorse_attack_s.rle': 'fd6a7108e6d60963c735bcbd01c97df716c95d544c91b7e6b4e1584c85ce1c25', 'art/army/heavyhorse_die.rle': 'f3bf9cd9ad9c6217a7c8f1a0d8fe212e3c367d59f33caaec43b16eabe70f8bc7', 'art/army/heavyhorse_die_s.rle': '3cf3a6d48b908d247e6cd149a0cf0b031bba816f18a6a930778f566fd248dc94', 'art/army/heavyhorse_idle.rle': 'c3702f4ba6ec465783fd5e8930d4aa9f6c5c75c94842fb136fee6e0151d1a624', 'art/army/heavyhorse_idle_s.rle': '0563a12a23f3a65e09e6d25e51c67738da70d82cca07873e75ee37ef6a5ee2e6', 'art/army/heavyhorse_walk.rle': '68b2d71c8dd3c58b50ec730371e4025ad1e997d0d2f252cd5e7933b6c6ffc8ee', 'art/army/heavyhorse_walk_s.rle': '38aefc664593812e31e13146d19d7a7759051a5b46eca93c837c588f9e5b76af', 'art/army/javelin_attack.rle': '7cec60037af8dca82e9ce6bf38101605ee99afcfb6294e1762b197715227e4ce', 'art/army/javelin_attack_s.rle': 'c2a4f2b40669a753ef17f804cd6cd4cf53c82b833068c9713174b07813cb25fa', 'art/army/javelin_die.rle': '13aacca15957abebf54c7b448e0bfcf51dbe6d235cfe991c0e42b9497ee1d48e', 'art/army/javelin_die_s.rle': '7c1e14db5f556776f7ddaa94cd7144d540f4a506f270ef7eb2bf19d2663cd990', 'art/army/javelin_idle.rle': '9a6a876b2e783a306950a6935d40e213011ba4b7ee1d22965489a4c72f8890b5', 'art/army/javelin_idle_s.rle': '29f01efb0b37ee053d8d363f51e0dbcccec3260166cead7d53c26b3a8fa6274d', 'art/army/javelin_walk.rle': 'ed38400e6e4fa907643abd65839a30511c803e58005021705b6d3ac0a1eb6eb9', 'art/army/javelin_walk_s.rle': 'aa746de12d05e38405a6e53d2cf8b518658679ab04a86c4f31466b115acfd14c', 'art/army/lancer_attack.rle': '4b2fa93de8a34457e5d6121fef98c0043ca39c26776ac64a221ae3fd630c439d', 'art/army/lancer_attack_s.rle': '682180026fe875d869c124dffada7775e75ce4137d9a9c7a3e906905fb693231', 'art/army/lancer_die.rle': 'd498e38ea6307f5257fc0e9bdf7373cdfbd812fd6fdc7ff33f5f5cfa16f673c2', 'art/army/lancer_die_s.rle': 'f2a111a5481d242245ce62f737035a4b50b1f013d984dd6407f756b423710503', 'art/army/lancer_idle.rle': 'a44a8fe9a05a249f6246317cd96164b49f08e139052b17a5e1a9e0864a119ce4', 'art/army/lancer_idle_s.rle': 'ba87f98b3b9321be79a72e8a18bbccef27f9e237d38b4fd5f35c8453f574fe31', 'art/army/lancer_walk.rle': '7c130e7db7a908430d6120c5ddebb9646005d44b54df79ecea3d20de959cac96', 'art/army/lancer_walk_s.rle': 'e052e1b07f949cb2891dabc85ef7c3d1a1af2d3fb89397b9cc93ddafc6e94700', 'art/army/retainer_attack.rle': '941b499b8abd939affe4dcc7544eabcb4acdaa46ca7827c1894ba3162f958caa', 'art/army/retainer_attack_s.rle': 'ceb51ebc8674fb1ed6357c63f724c279561081850f1cca9d07c542ac062e58f6', 'art/army/retainer_die.rle': '4abfb6675edf2fc2aba2de5d385bac8b8cb8738dd690dbd309bb4152ece00ef6', 'art/army/retainer_die_s.rle': '1564fd359bac55c1fe0ee2694ad6a269cf7866fbdeab59b08c7a73fdc9377a2a', 'art/army/retainer_idle.rle': '976d0329fbba951b8d418f725ab176199ca424f67f9aefffcbdd5b1f826998a7', 'art/army/retainer_idle_s.rle': '2fce5ac22f28baca5bcd74ad00390a1a5ea203d1d402cbd83da41b2af7957b99', 'art/army/retainer_walk.rle': 'f28bf22665b662f91f0790935b6f29ce2982058e15a01c20fa5374fd80ec232f', 'art/army/retainer_walk_s.rle': '3e6ec91252532d9e7d89bf9b2f14ebfd6120f240b3dc0d54081f35b53338bbff', 'art/army/rider_attack.rle': 'c0dfee9e461dec81fb1712315bfb6d7485d96f5a0adfe50a77b0717ae6e45bc9', 'art/army/rider_attack_s.rle': '334d4030b131c50d4c2c337151b5c3e89a277825928d6d3df01160e81987e627', 'art/army/rider_die.rle': '66166b6209d4f8004747925154d5ba02d99486d6556a5d54769da1f6a0d6481f', 'art/army/rider_die_s.rle': 'eb4976109619fc82b4baf20d1b9b9f7626b5c580948a28e1a73c93597804cfcf', 'art/army/rider_idle.rle': 'f64047c6e7ea984db0276cb0784b35bf4250bc82d60f2bfb45d357040de14e7f', 'art/army/rider_idle_s.rle': '0cd675e7779034f4cef89e622ed3e7698d08b8866d79b189a9c7ac1f16b22ed6', 'art/army/rider_walk.rle': '1389732fb8fec9777d417e127d63fe47f651e8925b24d3d28cd5b391555b8bd9', 'art/army/rider_walk_s.rle': 'f394a6b12e43a0722e129a739543aaa280a79170bef04c195614cd278d151c7e', 'art/army/shieldman_attack.rle': '369171e2e1a55da61d73c57d86723728928e7b09493efa78f7183b5fec1d2ca3', 'art/army/shieldman_attack_s.rle': '297cbccfddc4c1ed13321fc2af6ae5a6d34711ac44af733a01cabfeea782f90c', 'art/army/shieldman_die.rle': 'b6788857e9df038f12edda7d2421b64e7460f84f8fbecd58338586f8424d4e5a', 'art/army/shieldman_die_s.rle': 'b0a5eeca0184d4a3ebcfd6ada8094636ee7a84582f7822df522bc170dd22c580', 'art/army/shieldman_idle.rle': 'bdee5191476520712dc06ec5669c2319173b9d3e9c72ea22a554e37d8b1e625e', 'art/army/shieldman_idle_s.rle': 'a80d46aeced6a3465e834955d70d32e3a87273de4359da3ef5a2050be60445e1', 'art/army/shieldman_walk.rle': 'b9061dcb6e2127f189f0fb9f2bb740e7b2cee04a1b52ee393513143e2879f794', 'art/army/shieldman_walk_s.rle': '41fd836be3e613e90068152f6643ad26f2baae6e7a460e80f4ac7c083616a5c5', 'art/army/slinger_attack.rle': '1bfc5f4a2c93f048d19bb6273cbe74a7c51c7ea942c46c9480e111594ec1e42c', 'art/army/slinger_attack_s.rle': '01f22bdba49f09d4a84c54b13562eb6803a0c2b51e79d5973830972d1a143a89', 'art/army/slinger_die.rle': 'b9521131254f4d1c7a49c24d7a2fecfb48ef71a3e0e9586f9b65e2969a857024', 'art/army/slinger_die_s.rle': '3d24f8103bb8dec9de65d1ad6e036a59431cbcccf6e85dc2ac34407d0f9babad', 'art/army/slinger_idle.rle': '10e5fefebc4d6878e0309dcbe4bc112b2a4ba8d4e1e7760992986682e434ee99', 'art/army/slinger_idle_s.rle': 'bde62a413d0b80e065917e68e20ec896a74c22d575c0c58dfb872dd9d09cc6a6', 'art/army/slinger_walk.rle': '69796dfa7802b6fb4f64166d92117c8c0cddd3319b95e2efaa97b4658da4481c', 'art/army/slinger_walk_s.rle': '481601c0869852f5e59d2f8447a0094353afec89344dd886c37d93fefb3e5eaa', 'art/army/tribal_attack.rle': 'd87d8f04a14e8ac8185b8b4a1e1639444b782dda11cbcb2809eed863f4d53156', 'art/army/tribal_attack2.rle': None, 'art/army/tribal_attack2_s.rle': None, 'art/army/tribal_attack_s.rle': '2436fd7560f0132a30d4d89a0714ce94fb80ab13da64c8f22b118fe43d22eb49', 'art/army/tribal_die.rle': 'c2df8b6f207a5d78f6f9fee17b139ee069bcc34d1afbd7ce45f89f8dc83b6468', 'art/army/tribal_die_s.rle': '5f421ce561f00b1765bd7ffe54101470078ddd01a05d14f71e8978a7f3b5154a', 'art/army/tribal_idle.rle': '3e594afd838bc171ec85e3321d1a625a4321fd52808b56f7217bc4663687fc67', 'art/army/tribal_idle_s.rle': 'b906c0d9ed6b1f001bae7db82559b24995b4329d0e9c194110b2315d091ab2ff', 'art/army/tribal_walk.rle': '1db59676cdcc13a416b278c06c9bdf17560328639709b189fa747f9e005912c6', 'art/army/tribal_walk_s.rle': 'fc7624ace77cc026c650f032e127b29492615211f3047dda2a74c8c05e7c3420', 'art/army/watcher_attack.rle': '4f7401bfc0d6a3283ffcaa96652407141d22bcb494abac00bf5495a464b15a2c', 'art/army/watcher_attack_s.rle': '51a5392ea1046c44e56d05396ef0b4693f7ae35673b0a50c250df735b2082691', 'art/army/watcher_die.rle': 'd8380618cf11e099f06f4770b33cdda8c5bb115792d3487466a30d9533e0543a', 'art/army/watcher_die_s.rle': 'fbb0c7025031edb8d2f912cc85a479ac8b4c7eb57ef82b70af09359b8339da84', 'art/army/watcher_eye.rle': None, 'art/army/watcher_eye_s.rle': None, 'art/army/watcher_idle.rle': '7e2d82381c119cf89e0ee7e3eccd2694d2990ec9613cea15fcb6185c3dc5924c', 'art/army/watcher_idle_s.rle': '2c2ceebcce8b16c387cc00c63bf0f8a29b3d813e2bacf4a4a1e07c2406afc7b9', 'art/army/watcher_walk.rle': '232a631f27d409b012dead5950e13a64017008d81b3e077db327e3f2ae64bf8f', 'art/army/watcher_walk_s.rle': 'b2daffbe53ac37b485382de41277cb631850aa6ab9e61c9c2130f5549574b273', 'art/chram/motion/boar_attack.rle': 'a387689808260def932ee9623c802c2b1c9469e3c5be5486e0ccf6b7a1ac9f1b', 'art/chram/motion/boar_attack2.rle': None, 'art/chram/motion/boar_attack2_s.rle': None, 'art/chram/motion/boar_attack_s.rle': '7f1e8305bf6617235ef629e35914a34ed2409f4a0b05bb89b3580c494128ab3f', 'art/chram/motion/boar_die.rle': '7be0114c4a9bf83f393fd8c9f73b643737af04d34daabf1242355e88f822991a', 'art/chram/motion/boar_die_s.rle': '5a5ee889ffe9335aa1faea69c2e76e191f96d2463abc4d83550656e61e248f9e', 'art/chram/motion/boar_idle.rle': 'b817f0468398a5730f679df2a9b49dedababedeeec7d42c355ec0ea0211091ab', 'art/chram/motion/boar_idle_s.rle': 'cfbda97205d3c32f88536cec9df7f42d827be4a60243e64a9f655cf0b7a540d4', 'art/chram/motion/boar_walk.rle': '7eac99c4166ab6691399f1ee6634dc1ca56234bca9a2da03d8e0d3eea8559c9a', 'art/chram/motion/boar_walk_s.rle': '58460541b57ed580d96152d3feefa7af04f6e144817f9eea37888f2faa009697', 'art/chram/motion/leszy_attack.rle': 'e77ecb3ae1adc3b8eec91ff20bbde91ca00ab87fb147fd159b497791da56f176', 'art/chram/motion/leszy_attack_s.rle': 'd16f2062b362da466383c7fbbec7d3dea338f406b71be8ee75b41b83688981c5', 'art/chram/motion/leszy_die.rle': '99f4f517e916ab4dea212644d4949b7922fa96a9b07982fd65a3871d8078f6f7', 'art/chram/motion/leszy_die_s.rle': '36073dc8a354b38c1e11f9a232285119002988637bc4b587cdd748d375f32b56', 'art/chram/motion/leszy_idle.rle': '6534d10560737c096fb455fb8b5cffa9679886fb1d44a1f818bf767df6d809d5', 'art/chram/motion/leszy_idle_s.rle': '8e2bc1c78af8d355c71820af6ee3a05d7142b6db130a8a61f1d578ae27cced65', 'art/chram/motion/leszy_roots.rle': 'a52e84e94d1038acc624d540e8fa4b05e95696e5e41b88fdc073a6a849189bcd', 'art/chram/motion/leszy_roots_s.rle': 'd16f2062b362da466383c7fbbec7d3dea338f406b71be8ee75b41b83688981c5', 'art/chram/motion/leszy_walk.rle': 'fed903a7b04389f0047af9627fa2abd1a9084fb140aced462824d4af0d8ff243', 'art/chram/motion/leszy_walk_s.rle': 'dcbe7af7c19f4efa88d35ef24811dba1ab172df70ade96259038ed1d01767c63', 'art/chram/motion/mage_attack.rle': '013fe16c5cf2e77a2cba9b061e81dd332b6d27490bd0a19c1403043c32c8b053', 'art/chram/motion/mage_attack_s.rle': 'b4bb2e6a5fd98aab807c819a71b2083bb280581f574f2e9b6a143c2dcd48a8c5', 'art/chram/motion/mage_die.rle': '6b8c83307788aad831ed4132da08d695bb40d1fc2f157aa1fa967a377330a2a6', 'art/chram/motion/mage_die_s.rle': '5bafb5226040aec85d25061c399890210d02ced92d6ec04176d30ea5404e5208', 'art/chram/motion/mage_idle.rle': '213656452489b39c41c6c5901c8365096ef4a20cc995cbaca6828e9777369078', 'art/chram/motion/mage_idle_s.rle': '669280bf2a502feffceff1b693bbed52e65d7afa9e3c7f303c81c2407c76e91c', 'art/chram/motion/mage_walk.rle': '0725c0f867ff67cf2d59373e1ef2d4cafaba5a052b8fbc940805c1b9f2ef833e', 'art/chram/motion/mage_walk_s.rle': '12be7498dea124402a0e0785ec3d949f8c2b6c9e2fff3c6ea8de5e6cad141608', 'art/chram/motion/priest_attack.rle': 'dc6a0356c967c72d60ad62cbe8791a123960c1051ad006950b34ea9b1cc1666e', 'art/chram/motion/priest_attack_s.rle': '33f5c9c042bc626153bb0b3b4e70c5024e76763f445e62735e3c8efecfc4948a', 'art/chram/motion/priest_cast.rle': '642db9b6e1f7260ac9d16641e32f0dd434f3d9886e34f8045b6a31c5a8a2e153', 'art/chram/motion/priest_cast_s.rle': 'bbd242fddcdd337c3335f06026789629a46d50162679a64d63627f2662a1b500', 'art/chram/motion/priest_die.rle': '9c20e5d66026fb58d5a829a66cacb7d095da735565390c8b12db55bf5896045c', 'art/chram/motion/priest_die_s.rle': '043eb30fddd2674d6d3d264067d81ccbe6a7dea27f844cb560229c3c9a1f065d', 'art/chram/motion/priest_idle.rle': 'e9a53a92458428b154e66b15a210dfde7ca1065123604144f79f9c8316725602', 'art/chram/motion/priest_idle_s.rle': '18ec6e3522e422e4a52bf78849bd063efec2b9e14fd8163f89359012648e0b52', 'art/chram/motion/priest_walk.rle': 'f64aadef9a00fede4713f1e255754c51070b0e82a187388a87072588de855be2', 'art/chram/motion/priest_walk_s.rle': '2b7786177489e5980cae2e31193dafe27f41984cfbe1819b64c14219ba34f6b3', 'art/chram/motion/wolf_attack.rle': '33c811db2da33ce8064b97b40414bbdc14632511388fb67288c89f2eaf5f6318', 'art/chram/motion/wolf_attack2.rle': None, 'art/chram/motion/wolf_attack2_s.rle': None, 'art/chram/motion/wolf_attack_s.rle': 'd063bae6bd5ada20f953634300b93976051ea65ce7b9aeeb77259793622fb176', 'art/chram/motion/wolf_die.rle': 'a8c12f3e853539eb82bca8e3944eae67bf0912453e03a5455120a56ed016338e', 'art/chram/motion/wolf_die_s.rle': '6afd62757932afbcc514514d63fb779cdbe0982b4d9cfb0df31ac3cb09013735', 'art/chram/motion/wolf_idle.rle': 'fb9d362db347c9933d941649760cd0c5720b9caadfb524e4ff6ea858f965eb9a', 'art/chram/motion/wolf_idle_s.rle': '2498b115dc4e453b623d6535b19420c1d3d2a6b6708a0954275a148a57ca15bc', 'art/chram/motion/wolf_walk.rle': '434a0fd0ccde71b6b14e4bc6525ec7897964a81afc296c6af0d7d55fde4e28f5', 'art/chram/motion/wolf_walk_s.rle': 'f7f5856e57c8131f414252ef338cfbfd1b91a43c6bfebea484e554157851aefd', 'src/army.rs': '9f0ead303967ec37d7f66764e39abd516eef1bc221bcb8fd0b908f5f2097d2be', 'src/army/motion.ini': '27229c30f33691587166bdd4f32852e3b65b8d54edad4ab0b6b125b87d639660', 'src/army/tribal.ini': '0e36f81c29f4b8442a6897701ef6140481c367a6700c2f81b2528434eb7c4607', 'src/chram/motion.ini': 'ab7fe54b79a3d22c1fff4966f98ba2c807d3ce7301c3fff18eb6ee44850e6633', 'src/chram_motion.rs': 'bb314e52d34fe43c7cc6e644e702e76661856da49dda57dc04f918dd5ed890fa', 'src/runtime_art.rs': '66f91196c8afb782e58c45263fb7c1bc73efe5f2a9e8ec8d250e918860fd3c77', 'src/world.rs': '46b03bac622ebb195ba9a091adc96b2f2d486272734480406bfbae8e5362b301'}
with zipfile.ZipFile(assets14) as z:
    if sorted(z.namelist()) != sorted(expected14):
        raise ValueError("Unexpected patch scope")
    # Apply only the scout change to world.rs so RC1 inventory survives.
    world = engine / "src/world.rs"
    rc1 = "ab74fc18ef5ce508ad6bfd158c628a1e7836b3b92fdc82b2ecd024d99d5726c6"
    raw_world = world.read_bytes()
    if hashlib.sha256(raw_world.replace(b"\r\n", b"\n")).hexdigest() == rc1:
        world.write_bytes(raw_world.replace(b"\r\n", b"\n"))
        expected14["src/world.rs"] = rc1
    for rel, digest in expected14.items():
        path = engine / rel
        if not path.resolve().is_relative_to(engine) or (hashlib.sha256(path.read_bytes()).hexdigest() if path.exists() else None) != digest:
            raise ValueError(f"Incompatible source or asset: {rel}, digest {hashlib.sha256(path.read_bytes()).hexdigest() if path.exists() else None}")
    for rel in expected14:
        if rel == "src/world.rs":
            code = world.read_text(encoding="utf-8")
            anchor = "            // An idle cow shows its grazing"
            assert code.count(anchor) == 1
            patch = z.read(rel).decode("utf-8")
            pos = patch.index("            // The scout uses the existing sight state.")
            world.write_text(code.replace(anchor, patch[pos:patch.index(anchor,pos)] + anchor), encoding="utf-8", newline="\n")
        else:
            (engine / rel).write_bytes(z.read(rel))
print("Slavic units: installed 14 unit sets, with alternate attacks and scout ability.")

# Keep the dedicated scout eye from army::ICONS instead of replacing it with a base game command.
hud14 = engine / "src/hud.rs"
body14 = hud14.read_text(encoding="utf-8")
key14 = '("sl_eye", 229u32), '
assert body14.count(key14) == 1
hud14.write_text(body14.replace(key14, "").replace("These four commands", "These three commands"), encoding="utf-8", newline="\n")
