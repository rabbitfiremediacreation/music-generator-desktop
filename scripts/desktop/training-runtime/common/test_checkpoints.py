import unittest

from common.checkpoints import CONFIG, WEIGHTS, Checkpoints
from common.request import Options
from common.testing import OPTIONS, FolderTest, reported_events

RELEASE = {"revision": "abc"}


class CheckpointsTest(FolderTest):
    def setUp(self):
        super().setUp()
        self.checkpoints = Checkpoints(self.folder)

    def bind(self, keys=("a",), **options):
        self.checkpoints.bind(RELEASE, list(keys), Options(**OPTIONS | options))

    def save(self, step):
        with reported_events() as reported, self.checkpoints.saving(step) as folder:
            folder.mkdir(parents=True)
            for name in (CONFIG, WEIGHTS):
                (folder / name).write_text(str(step))
        return reported

    def test_continues_with_the_highest_step(self):
        self.bind()
        self.assertEqual(self.checkpoints.latest(), 0)
        for step in (5, 10, 9):
            self.save(step)
        self.bind()
        self.assertEqual(self.checkpoints.latest(), 10)

    def test_announces_the_folder_of_a_complete_adapter(self):
        folder = self.folder / "checkpoints" / "step-5"
        self.assertEqual(self.save(5), [{"type": "checkpoint", "step": 5, "folder": str(folder)}])
        (folder / WEIGHTS).unlink()
        self.assertEqual(self.checkpoints.latest(), 0)

    def test_refuses_checkpoints_of_other_inputs(self):
        self.bind()
        self.bind(["b"])
        self.save(5)
        self.bind(["b"])
        self.assert_code("checkpoint_mismatch", self.bind, ["a"])
        with self.subTest("options"), self.assertRaisesRegex(Exception, "checkpoint_mismatch"):
            self.bind(["b"], rank=8)

    def test_publishes_without_a_second_copy(self):
        self.save(5)
        result = self.checkpoints.publish(5, self.folder / "output")
        self.assertTrue((self.checkpoints.step(5) / WEIGHTS).samefile(result["weights"]))
        self.assertEqual(result["config"], str(self.folder / "output" / CONFIG))


if __name__ == "__main__":
    unittest.main()
