"""Developer tool: generate the batch graph for the pinned Libra FP32 predictor.

Usage: python prepare_batch_predictor.py path/to/predictor.onnx
The graph references immutable tensors in that file. No model weights are shipped.
"""
import hashlib
import mmap
from pathlib import Path
import sys

import onnx
from onnx import external_data_helper, numpy_helper


def prepare(source, destination):
    with source.open("rb") as file, mmap.mmap(file.fileno(), 0, access=mmap.ACCESS_READ) as data:
        if hashlib.sha256(data).hexdigest() != "a4eecb0ec7842075f8d91e2ae32e62b399f220c334a8e3c63491e2d1a3792fc2":
            raise ValueError("Unexpected predictor. Review the input axes and reshapes before updating.")
        model = onnx.load(source)
        graph = model.graph
        for port in [*graph.input, *graph.output]:
            axis = 1 if port.name in ("past_k", "past_v", "present_k", "present_v") else 0
            assert port.type.tensor_type.shape.dim[axis].dim_value == 1
            port.type.tensor_type.shape.dim[axis].dim_param = "batch"
        nodes = {out: node for node in graph.node for out in node.output}
        for node in graph.node:
            if node.op_type == "Reshape" and nodes[node.input[1]].op_type == "Constant":
                tensor = nodes[node.input[1]].attribute[0].t
                shape = numpy_helper.to_array(tensor).copy()
                assert shape[0] == 1
                shape[0] = 0  # ONNX copies the corresponding input dimension.
                tensor.CopyFrom(numpy_helper.from_array(shape))
        for tensor in graph.initializer:
            raw = tensor.raw_data
            assert raw
            offset = data.find(raw)
            assert offset >= 0
            external_data_helper.set_external_data(tensor, "predictor.onnx", offset, len(raw))
            tensor.ClearField("raw_data")
    destination.write_bytes(model.SerializeToString())


if __name__ == "__main__":
    prepare(Path(sys.argv[1]), Path(__file__).with_name("predictor_batch_v1.onnx"))
