module blinky #(
    parameter HDLX_clk_0__size,
    parameter HDLX_clk_0__speed
)(
    input i_clk,
    input i_arst,
    output o_led
);

    reg [HDLX_clk_0__size-2:0] cnt = 0;
    reg r_led = 1'b0;

    always @(posedge i_clk or negedge i_arst) begin
        if (~i_arst) begin
            cnt = 0;
            r_led = 1'b0;
        end
        else begin
            if (cnt == HDLX_clk_0__speed) begin
                cnt = 0;
                r_led = ~r_led;
            end
            else begin
                cnt = cnt + 1'b1;
            end
        end
    end

    assign o_led = r_led;

endmodule;
